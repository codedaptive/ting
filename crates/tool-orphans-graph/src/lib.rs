//! Load a query’s symbols, files, containment and uses once, sharing them across the rules.

mod conforming_types;
mod counted_uses;
mod file_text;
mod load_ancestors;
mod load_containers;
mod load_uses;
mod member_kinds;
mod prepare_run;
mod run_state;
mod span;
mod swift_group;
mod type_kinds;
mod with_details;

pub use run_state::RunState;
pub use with_details::cached_nodes;
pub use file_text::file_lines;
pub use file_text::file_parse;
pub use file_text::file_text;
pub use with_details::with_details;
pub use span::Span;
pub use span::span_lines;
pub use load_ancestors::load_ancestors;
pub use prepare_run::prepare_run;
pub use span::inside_of;
pub use counted_uses::counted_uses;
pub use conforming_types::conforming_types;
pub use conforming_types::external_by_type;
pub use member_kinds::MEMBER_KINDS;
pub use type_kinds::TYPE_KINDS;
