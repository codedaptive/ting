//! `callees`: the callees of a symbol, as the fork's `handleCallees` prints them (`symbols::neighbour_answer`).

pub mod callees_definition;
pub mod handle_callees;
pub use callees_definition::callees_definition;
pub use handle_callees::handle_callees;
