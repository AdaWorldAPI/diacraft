//! `cargo fuzz run mxfile_page`: bytes as the cells of a plain page, as a recipe of cells with styles, geometry, parents, layers and flags the fuzzer chooses, plain and compressed, or as that
//! recipe in a page whose settings it chooses: the model a read makes of the cells, with the real limits and with small ones.
//!
//! How the input is read, and the properties it is held to, are in `src/page.rs`, which this target and the reader's tests include by its path: no panic, no hang, the work never past its
//! budget whether the read gives a drawing or a refusal, the same answer twice and the same compressed as plain, a refusal of a class a page can have, a drawing that holds the model's
//! caps with every shape's id its own and every number a cell holds a number the model can hold, a page of a size above 0, and no text that XML cannot write.
#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../src/page.rs"]
mod page;

fuzz_target!(|data: &[u8]| page::check(data));
