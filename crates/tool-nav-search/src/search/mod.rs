//! `search`: the node search by name, as the fork's `handleSearch` prints it. `search_hits` is the hits
//! before their text. `SearchTool` serves it, a session call with its tokens-saved estimate (`handle_search_noting`).

mod format_search_results;
pub mod handle_search;
mod handle_search_noting;
mod scoped_search_hits;
pub mod search_definition;
mod search_hits;
mod search_parts;
mod search_tool;
mod search_tool_call;
pub use format_search_results::format_search_results;
pub use handle_search::handle_search;
pub(crate) use scoped_search_hits::scoped_search_hits;
pub use search_definition::search_definition;
pub use search_hits::search_hits;
pub use search_tool::SearchTool;
