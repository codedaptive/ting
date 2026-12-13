//! `RustCrateGraph`: the project's crates and which of them each depends on.

use std::collections::{BTreeMap, BTreeSet};

use crate::rust_crate::RustCrate;

/// The project's crates (the fork's `RustCrateGraph`), read by `rust_crate_graph`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RustCrateGraph {
    /// The project's crates by directory: the root package's is `""`.
    pub crates: BTreeMap<String, RustCrate>,
    /// A crate's directory → itself and every project crate it depends on, transitively.
    pub reach: BTreeMap<String, BTreeSet<String>>,
}
