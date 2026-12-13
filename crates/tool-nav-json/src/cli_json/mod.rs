//! The CLI's JSON projections of nodes and edges, shared by the `callers` and `impact` answers
//! and public for the CLI commands that print the same shapes: `cli_node` (the compact node), `definition_node`
//! (a definition as the CLI heads it) and `edge_with_provenance` (an edge's own fields with its `provenance`).

mod cli_node;
mod definition_node;
mod edge_with_provenance;

pub use cli_node::cli_node;
pub use definition_node::definition_node;
pub use edge_with_provenance::edge_with_provenance;
