//! Query paths: the fork's query-paths.ts, file-path recognition for explore queries. Spans that name files
//! (`src/routes/[id]/+page.svelte`, `chat-manager.ts`, `background-image-table`) are resolved against the indexed
//! file list and pinned, with their line references, instead of being shredded into words. Pure string work: the
//! two questions that need the disk or the index are asked of the caller (`QueryPathOptions`).

mod basename_stems;
pub mod extract_query_paths;
mod kebab_pass;
mod line_anchor_pass;
mod lower_path_index;
mod normalize_span;
mod path_pass;
mod pin_state;
mod pin_state_pinnable_matches;
mod query_might_contain_paths;
mod query_path_extraction;
mod query_path_options;
mod query_symbol_tokens;
mod resolve_span;
mod strip_wrapping;
pub use extract_query_paths::extract_query_paths;
pub use query_might_contain_paths::query_might_contain_paths;
pub use query_path_extraction::QueryLineAnchor;
pub use query_path_extraction::QueryPathExtraction;
pub use query_path_extraction::QuerySetAsideMatch;
pub use query_path_options::QueryPathOptions;
