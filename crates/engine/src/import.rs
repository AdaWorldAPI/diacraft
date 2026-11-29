//! What an import tells the person: [`Imported`] is what the open of a draw.io file did beside the drawing, which `file.open` gives as the result's `imported` field
//! ([`Imported::to_json`], [`Imported::from_json`]), and [`words()`] is the card's sentences for it, one for each class that applies, with its count. The window reads the field and words it
//! here, and keeps no copy of the sentences, as it words the save note with `across::words` and the check after a save with `check::words`. The work is `drawiofile::words`'s.

pub use crate::drawiofile::words::{CASES_KEPT, Imported, MAX_NOTES, Note, what_changed, words};
