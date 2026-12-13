//! Pascal outline for reference resolution.

mod blank_pascal_comments;
mod file_outline;
mod is_data_kind;
mod is_routine;
mod longest_declaration;
mod needs_arguments;
mod pascal_memo;
mod pascal_memo_clear;
mod pascal_name_index;
mod pascal_named;
mod pascal_routine_names;
mod routine_header;
mod scope_found;

pub use blank_pascal_comments::blank_pascal_comments;
pub use file_outline::FileOutline;
pub use is_data_kind::is_data_kind;
pub use is_routine::is_routine;
pub use longest_declaration::longest_declaration;
pub use needs_arguments::needs_arguments;
pub use pascal_memo::PascalMemo;
pub use pascal_name_index::pascal_name_index;
pub use pascal_named::pascal_named;
pub use pascal_routine_names::pascal_routine_names;
pub use routine_header::RoutineHeader;
pub use scope_found::ScopeFound;
