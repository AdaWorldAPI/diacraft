//! The masters selected in the Shapes window's gallery, and how the keyboard moves among its tiles (to
//! -15). Pure: the window draws the tiles and hands this their places.
//!
//! A master is named by its key (`MasterInfo::key`). The selection keeps the order the masters were chosen in, which is the order Ctrl+Enter
//! inserts them.

/// The masters selected, in the order chosen, and the one the keyboard is on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    keys: Vec<String>,
}

impl Selection {
    /// The selected masters' keys, in the order chosen.
    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys.iter().any(|k| k == key)
    }

    /// A click on the tile of `key`: alone selected; with Ctrl, added, or taken out if it was selected; with Shift, added and no other
    /// (a range was not seen).
    pub fn click(&mut self, key: &str, ctrl: bool, shift: bool) {
        if ctrl {
            self.toggle(key);
        } else if shift {
            self.add(key);
        } else {
            self.only(key);
        }
    }

    /// The master `key` alone.
    pub fn only(&mut self, key: &str) {
        self.keys.clear();
        self.keys.push(key.to_owned());
    }

    /// Adds `key` unless it is selected.
    pub fn add(&mut self, key: &str) {
        if !self.contains(key) {
            self.keys.push(key.to_owned());
        }
    }

    /// Selects `key`, or takes it out when it is selected.
    pub fn toggle(&mut self, key: &str) {
        if self.contains(key) {
            self.keys.retain(|k| k != key);
        } else {
            self.keys.push(key.to_owned());
        }
    }

    /// Every master of `keys`, in their order.
    pub fn all(&mut self, keys: impl IntoIterator<Item = String>) {
        self.keys = keys.into_iter().collect();
    }

    pub fn clear(&mut self) {
        self.keys.clear();
    }

    /// Keeps the selected masters that are among `listed`.
    pub fn retain_listed(&mut self, listed: &std::collections::HashSet<String>) {
        self.keys.retain(|k| listed.contains(k));
    }
}

/// Where a key moves the keyboard among the tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// To the tile before or after, in the gallery's order.
    Previous,
    Next,
    /// To the tile in the row above or below, at the same column or the row's last.
    Up,
    Down,
    /// To the first and the last tile of the row.
    RowStart,
    RowEnd,
    /// To the first and the last tile of the column.
    ColumnStart,
    ColumnEnd,
}

/// The tiles of the gallery as the window laid them out: rows of keys from the top, each from the left.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    rows: Vec<Vec<String>>,
}

impl Grid {
    /// Starts a new row, for the first tile of a section or the next row of one.
    pub fn row(&mut self, keys: impl IntoIterator<Item = String>) {
        let row: Vec<String> = keys.into_iter().collect();
        if !row.is_empty() {
            self.rows.push(row);
        }
    }

    /// Every key, in the gallery's order.
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.rows.iter().flatten()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys().any(|k| k == key)
    }

    pub fn first(&self) -> Option<&str> {
        self.keys().next().map(String::as_str)
    }

    /// The row and column of `key`.
    fn place(&self, key: &str) -> Option<(usize, usize)> {
        self.rows.iter().enumerate().find_map(|(r, row)| row.iter().position(|k| k == key).map(|c| (r, c)))
    }

    /// The key `from` moves to; `from` itself where there is nowhere to go, and the first tile when `from` is not in the grid.
    pub fn go(&self, from: &str, to: Move) -> Option<String> {
        let Some((row, column)) = self.place(from) else { return self.first().map(str::to_owned) };
        let in_row = |r: usize, c: usize| self.rows.get(r).and_then(|row| row.get(c.min(row.len().saturating_sub(1))));
        let column_rows = || (0..self.rows.len()).filter(|r| self.rows.get(*r).is_some_and(|row| row.len() > column));
        let found = match to {
            Move::Previous => self.keys().take_while(|k| *k != from).last(),
            Move::Next => self.keys().skip_while(|k| *k != from).nth(1),
            Move::Up => row.checked_sub(1).and_then(|r| in_row(r, column)),
            Move::Down => in_row(row.saturating_add(1), column),
            Move::RowStart => in_row(row, 0),
            Move::RowEnd => in_row(row, usize::MAX),
            Move::ColumnStart => column_rows().next().and_then(|r| in_row(r, column)),
            Move::ColumnEnd => column_rows().next_back().and_then(|r| in_row(r, column)),
        };
        Some(found.map_or_else(|| from.to_owned(), Clone::clone))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// Basic Shapes at three columns: the Quick Shapes (four) and, in their own rows, the other eight.
    fn grid() -> Grid {
        let mut grid = Grid::default();
        for row in [&["a", "b", "c"][..], &["d"], &["e", "f", "g"], &["h", "i", "j"], &["k", "l"]] {
            grid.row(row.iter().map(|s| (*s).to_owned()));
        }
        grid
    }

    #[test]
    fn a_click_selects_one_ctrl_toggles_and_shift_adds_only_the_clicked() {
        let mut s = Selection::default();
        s.click("a", false, false);
        s.click("b", true, false);
        s.click("d", false, true);
        assert_eq!(s.keys(), ["a", "b", "d"], "Shift adds the clicked master and no range");
        s.click("d", false, true);
        assert_eq!(s.keys(), ["a", "b", "d"], "twice is once");
        s.click("b", true, false);
        assert_eq!(s.keys(), ["a", "d"]);
        s.click("c", false, false);
        assert_eq!(s.keys(), ["c"]);
        s.all(grid().keys().cloned());
        assert_eq!(s.keys().len(), 12);
        s.retain_listed(&["a".to_owned(), "l".to_owned(), "z".to_owned()].into_iter().collect());
        assert_eq!(s.keys(), ["a", "l"]);
        s.clear();
        assert!(s.keys().is_empty() && !s.contains("a"));
    }

    #[test]
    fn arrows_home_end_and_the_page_keys_move_along_rows_and_columns() {
        let g = grid();
        let go = |from: &str, m: Move| g.go(from, m).unwrap();
        assert_eq!((go("a", Move::Next), go("d", Move::Previous), go("c", Move::Next)), ("b".into(), "c".into(), "d".into()));
        assert_eq!((go("a", Move::Previous), go("l", Move::Next)), ("a".into(), "l".into()), "the ends stay");
        assert_eq!((go("b", Move::Down), go("d", Move::Down), go("d", Move::Up)), ("d".into(), "e".into(), "a".into()));
        assert_eq!(
            (go("g", Move::Down), go("j", Move::Down), go("a", Move::Up), go("k", Move::Down)),
            ("j".into(), "l".into(), "a".into(), "k".into())
        );
        assert_eq!((go("b", Move::RowEnd), go("c", Move::RowStart), go("d", Move::RowEnd)), ("c".into(), "a".into(), "d".into()));
        assert_eq!((go("b", Move::ColumnEnd), go("l", Move::ColumnStart)), ("l".into(), "b".into()), "the column passes over the short row");
        assert_eq!((go("c", Move::ColumnEnd), go("a", Move::ColumnEnd)), ("j".into(), "k".into()));
        assert_eq!(g.go("zz", Move::Next).as_deref(), Some("a"), "a key that is gone starts at the first");
        assert_eq!(Grid::default().go("a", Move::Next), None);
    }
}
