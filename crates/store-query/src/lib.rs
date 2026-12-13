//! Predicates, projections and row mapping shared by the index operations.

mod insert_or_ignore;
pub use insert_or_ignore::{ascending, insert_or_ignore, kinds_in, prerequisite_kinds_term, projected, query_mapped};
mod reference_kinds_in;
pub use reference_kinds_in::{reference_kinds_in, text_column, text_eq, text_in_chunks, IN_CHUNK};
