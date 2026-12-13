//! `declared`: the declaration named `name` in a fixture file, for the Rust rule tests.

use crate::context::MemoryContext;
use crate::context::ResolutionContext;
use ::shared_model::Node;

/// The node named `name` declared in `file` of `ctx`; a fixture that does not declare it is a broken fixture.
pub fn declared(ctx: &MemoryContext, file: &str, name: &str) -> Node {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("{file}: no {name}"))
}
