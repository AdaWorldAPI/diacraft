//! Where the name of a placeholder is found: in the cell's own properties, then in each
//! ancestor's up to the page's root cell, then in the file's `vars`, and last among the names draw.io predefines.
//!
//! **The properties come first**, so that a property that is called `page` or `id` is what a person who wrote it meant; the predefined names are the answer for a name no property has.
//! A name found in the text's own cell is a field of the shape (the caller makes the row `Prop.<row>`), and every other find is a text, copied at import.
//!
//! **Work.** A lookup is charged its name (its bytes, which the hash and the one compare that confirms a find walk) and one step for each cell it looks in, before it looks. A cell's properties
//! are found by **the hash of their names**, in an index made once for the cell and the page and charged by the bytes of the names it hashes, so that a wrapper of 300,000 properties asked
//! 300,000 names is a hash each and not a search of names that compares them byte by byte (names that are alike in all but their last bytes make every compare as long as the name, which a
//! sorted index charged by its levels and not by its bytes let through). A name longer than [`MAX_NAME_BYTES`] is found nowhere: no label of a read holds one. The walk up the parents stops
//! at the model's depth, which the reader of the cells already holds the chain to, so a hostile chain is 200 steps a name and the caller keeps each name's answer for the label.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::{BuildHasher, RandomState};

use crate::cells::{Cell, CellId, Graph};
use crate::error::DrawioError;
use crate::limits::MAX_CELL_DEPTH;
use crate::report::{Reading, Unit};

/// The longest name of a property that a placeholder can name, in bytes: past it a property is never found by name (its row is made all the same), so that no compare of two names costs
/// more than this.
pub(super) const MAX_NAME_BYTES: usize = 4_096;

/// The places of a property list's names: the first property of each hash of a name.
type Index = HashMap<u64, u32>;

/// The most steps up the parents one lookup takes: the depth the cells are held to, and the layer and the root above them.
const MAX_UP: usize = MAX_CELL_DEPTH + 4;

/// The most bytes of a cell's id that `%id%` copies.
const MAX_ID_BYTES: usize = 4_096;

/// What the name of a placeholder stands for.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Found<'a> {
    /// The text's own cell holds a property of this name, at this place among its properties: the shape has a row for it, and the placeholder is a field of it.
    Own(usize),
    /// A property of an ancestor, of the page's root cell or of the file: its value, to be copied.
    Text(&'a str),
    /// `%id%`, `%width%` and `%height%`: made from the cell, to be copied.
    Made(String),
    /// `%page%`: the page's name, a field.
    PageName,
    /// `%pagenumber%`: the page's place among the pages, a field.
    PageNumber,
    /// `%pagecount%`: how many pages the drawing has, a field.
    PageCount,
    /// `%filename%`: the name of the drawing's file, a field.
    FileName,
    /// `%date%`, `%time%` and `%timestamp%`: a text that needs a clock, which a read does not have.
    Clock,
    /// Nothing has this name.
    Nowhere,
}

/// The cell a lookup starts from and what it can see.
pub(super) struct Ask<'a> {
    pub(super) graph: &'a Graph,
    pub(super) vars: &'a [(String, String)],
    /// The cell whose label is read, as the file has it.
    pub(super) cell: &'a Cell,
    pub(super) cid: CellId,
    /// The cell is the shape being made: its properties are the shape's rows, and a placeholder that names one is a field. Else its properties are copied like an ancestor's.
    pub(super) own: bool,
}

/// The indexes of property lists by name, for the page being read and for the file's `vars`.
#[derive(Default)]
pub(super) struct Lookups {
    /// By the index of the cell in the page's list.
    cells: HashMap<usize, Index>,
    /// The same for the file's `vars`, made once.
    vars: Option<Index>,
    /// The hasher of the names: its keys are the process's own, so that no file can make names that collide.
    state: RandomState,
}

/// The index of a property list: the first position of each hash of a name that is short enough. Charged by the properties and the bytes of the names it hashes before it is made, which is
/// all of its work: no name is compared with another.
fn index(reading: &mut Reading<'_>, props: &[(String, String)], state: &RandomState) -> Result<Index, DrawioError> {
    let bytes: u64 = props.iter().map(|p| u64::try_from(p.0.len().min(MAX_NAME_BYTES)).unwrap_or(u64::MAX)).sum();
    reading.charge(Unit::LabelSteps, u64::try_from(props.len()).unwrap_or(u64::MAX).saturating_add(bytes))?;
    let mut at: Index = HashMap::new();
    at.try_reserve(props.len()).map_err(|_| DrawioError::out_of_memory())?;
    for (i, (name, _)) in props.iter().enumerate() {
        if name.len() <= MAX_NAME_BYTES
            && let Ok(i) = u32::try_from(i)
        {
            at.entry(state.hash_one(name.as_str())).or_insert(i);
        }
    }
    Ok(at)
}

/// The place of the property `name` in `props`, by `hash`, the hash of the name (made once for the name, and not once for each cell the lookup passes): the first of that name. One compare
/// confirms a find, as long as the name, which the lookup was charged for.
fn search(reading: &mut Reading<'_>, index: &Index, props: &[(String, String)], (name, hash): (&str, u64)) -> Result<Option<usize>, DrawioError> {
    reading.charge(Unit::LabelSteps, 1)?;
    let found = index.get(&hash).and_then(|i| usize::try_from(*i).ok());
    Ok(found.filter(|i| props.get(*i).is_some_and(|p| p.0 == name)))
}

impl Lookups {
    /// Forgets the indexes of the page that was read: the next page's cells are other cells.
    pub(super) fn new_page(&mut self) {
        self.cells.clear();
    }

    /// The place of the property asked for (its name and its hash) in the properties of the cell at `key`, making the cell's index on the first ask.
    fn in_cell(
        &mut self,
        reading: &mut Reading<'_>,
        key: usize,
        props: &[(String, String)],
        asked: (&str, u64),
    ) -> Result<Option<usize>, DrawioError> {
        let at = match self.cells.entry(key) {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(room) => room.insert(index(reading, props, &self.state)?),
        };
        search(reading, at, props, asked)
    }

    /// The place of the property asked for among the file's `vars`.
    fn in_vars(&mut self, reading: &mut Reading<'_>, vars: &[(String, String)], asked: (&str, u64)) -> Result<Option<usize>, DrawioError> {
        if self.vars.is_none() {
            self.vars = Some(index(reading, vars, &self.state)?);
        }
        match &self.vars {
            Some(at) => search(reading, at, vars, asked),
            None => Ok(None),
        }
    }

    /// What `name` stands for, seen from the cell `ask` names: its own properties, the ancestors', the page's root cell's, the file's, and then the predefined names. Charged before it looks.
    pub(super) fn find<'a>(&mut self, reading: &mut Reading<'_>, ask: &Ask<'a>, name: &str) -> Result<Found<'a>, DrawioError> {
        reading.charge(Unit::LabelSteps, u64::try_from(name.len()).unwrap_or(u64::MAX).saturating_add(1))?;
        if name.len() <= MAX_NAME_BYTES {
            // The name is hashed once, whatever the number of cells it is looked for in.
            let asked = (name, self.state.hash_one(name));
            let (mut at, mut up) = (Some(ask.cid), 0usize);
            while let Some(id) = at {
                if up > MAX_UP {
                    break;
                }
                up += 1;
                reading.charge(Unit::LabelSteps, 1)?;
                let Some(cell) = ask.graph.cell(id) else { break };
                if let Some(user) = cell.user.as_deref().filter(|u| !u.props.is_empty())
                    && let Some(i) = self.in_cell(reading, id.index(), &user.props, asked)?
                {
                    let value = user.props.get(i).map_or("", |p| p.1.as_str());
                    return Ok(if ask.own && id == ask.cid { Found::Own(i) } else { Found::Text(value) });
                }
                at = cell.parent;
            }
            if !ask.vars.is_empty()
                && let Some(i) = self.in_vars(reading, ask.vars, asked)?
            {
                return Ok(Found::Text(ask.vars.get(i).map_or("", |p| p.1.as_str())));
            }
        }
        Ok(predefined(ask, name))
    }
}

/// A number of px as text: the shortest that reads back as it.
fn px_text(n: f64) -> String {
    if n.is_finite() { format!("{n}") } else { "0".to_owned() }
}

/// A prefix of `text` of at most `max` bytes, cut where a character ends.
pub(super) fn cut(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text.get(..end).unwrap_or("")
}

/// The names draw.io predefines, for a name no property has.
fn predefined<'a>(ask: &Ask<'a>, name: &str) -> Found<'a> {
    let size = |pick: fn(&crate::geom::Geometry) -> f64| ask.cell.geometry.as_deref().map_or(0.0, pick);
    match name {
        "id" => Found::Made(cut(&ask.cell.id, MAX_ID_BYTES).to_owned()),
        "width" => Found::Made(px_text(size(|g| g.width))),
        "height" => Found::Made(px_text(size(|g| g.height))),
        "page" => Found::PageName,
        "pagenumber" => Found::PageNumber,
        "pagecount" => Found::PageCount,
        "filename" => Found::FileName,
        "date" | "time" | "timestamp" => Found::Clock,
        _ => Found::Nowhere,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::Limits;

    fn props(names: &[&str]) -> Vec<(String, String)> {
        names.iter().map(|n| ((*n).to_owned(), format!("v-{n}"))).collect()
    }

    #[test]
    fn an_index_finds_the_first_of_a_name_and_nothing_for_a_name_that_is_not_there() {
        let limits = Limits::default();
        let mut reading = Reading::new(&limits);
        let state = RandomState::new();
        let list = props(&["b", "a", "c", "a", "", "b"]);
        let at = index(&mut reading, &list, &state).unwrap();
        let find = |reading: &mut Reading<'_>, name: &str| search(reading, &at, &list, (name, state.hash_one(name))).unwrap();
        assert_eq!(find(&mut reading, "a"), Some(1), "the first of the two");
        assert_eq!(find(&mut reading, "b"), Some(0));
        assert_eq!(find(&mut reading, "c"), Some(2));
        assert_eq!(find(&mut reading, "d"), None);
        assert_eq!(find(&mut reading, ""), Some(4));
        assert_eq!(search(&mut reading, &Index::new(), &[], ("a", state.hash_one("a"))).unwrap(), None);
    }

    #[test]
    fn a_name_longer_than_a_placeholder_can_name_is_not_in_the_index() {
        let limits = Limits::default();
        let mut reading = Reading::new(&limits);
        let state = RandomState::new();
        let long = "x".repeat(MAX_NAME_BYTES + 1);
        let list = props(&["a", &long]);
        let at = index(&mut reading, &list, &state).unwrap();
        assert_eq!(at.len(), 1);
        assert_eq!(search(&mut reading, &at, &list, (&long, state.hash_one(long.as_str()))).unwrap(), None);
    }

    #[test]
    fn the_index_of_a_list_is_charged_by_its_properties_and_the_bytes_of_its_names_and_a_find_is_a_step() {
        let limits = Limits::default();
        let mut reading = Reading::new(&limits);
        let state = RandomState::new();
        let names: Vec<String> = (0..1_000).map(|i| format!("n{i}")).collect();
        let list: Vec<(String, String)> = names.iter().map(|n| (n.clone(), String::new())).collect();
        let at = index(&mut reading, &list, &state).unwrap();
        let bytes: usize = names.iter().map(String::len).sum();
        assert_eq!(reading.report.work.label_steps, (1_000 + bytes) as u64, "a step for each property and one for each byte of the names");
        search(&mut reading, &at, &list, ("n7", state.hash_one("n7"))).unwrap();
        assert_eq!(reading.report.work.label_steps, (1_000 + bytes + 1) as u64);
    }

    #[test]
    fn names_alike_in_all_but_their_last_byte_are_each_found_with_one_hash() {
        let limits = Limits::default();
        let mut reading = Reading::new(&limits);
        let state = RandomState::new();
        let names: Vec<String> = (0..500).map(|i| format!("{}{i:04}", "p".repeat(4_000))).collect();
        let list: Vec<(String, String)> = names.iter().map(|n| (n.clone(), String::new())).collect();
        let at = index(&mut reading, &list, &state).unwrap();
        for (i, n) in names.iter().enumerate() {
            assert_eq!(search(&mut reading, &at, &list, (n, state.hash_one(n.as_str()))).unwrap(), Some(i));
        }
        let absent = format!("{}9999", "p".repeat(4_000));
        assert_eq!(search(&mut reading, &at, &list, (&absent, state.hash_one(absent.as_str()))).unwrap(), None);
    }

    #[test]
    fn a_text_is_cut_where_a_character_ends() {
        assert_eq!(cut("abc", 2), "ab");
        assert_eq!(cut("a\u{e9}b", 2), "a", "the cut falls inside the second character");
        assert_eq!(cut("a\u{e9}b", 3), "a\u{e9}");
        assert_eq!(cut("abc", 10), "abc");
        assert_eq!(cut("\u{e9}", 1), "");
        assert_eq!(px_text(120.0), "120");
        assert_eq!(px_text(0.5), "0.5");
        assert_eq!(px_text(f64::NAN), "0");
    }
}
