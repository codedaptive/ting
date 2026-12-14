//! Symbol lookup: the fork's symbol-lookup.ts. The single path from a name a person or agent typed to the
//! node(s) it means, so every verb that takes a name resolves it the same way.

mod definition_groups;
pub mod group_definitions;
pub mod is_qualified_symbol;
mod last_qualifier_part;
pub mod lookup_symbol_nodes;
mod matches_symbol;
pub mod qualified_symbol_matches;
mod rust_path_prefixes;
mod scope_text;
mod symbol_lookup_host;
mod symbol_lookup_result;
pub use definition_groups::DefinitionGroups;
pub use group_definitions::group_definitions;
pub use is_qualified_symbol::is_qualified_symbol;
pub use last_qualifier_part::last_qualifier_part;
pub use lookup_symbol_nodes::lookup_symbol_nodes;
pub use matches_symbol::matches_symbol;
pub use qualified_symbol_matches::qualified_symbol_matches;
pub use rust_path_prefixes::RUST_PATH_PREFIXES;
pub use symbol_lookup_host::SymbolLookupHost;
pub use symbol_lookup_result::SymbolLookupResult;

mod project;
pub use project::{generated_files, ProjectLookup};

#[cfg(feature = "contracts")]
pub mod contracts;
