//! Qualified for reference resolution.

mod erlang_arity_name;
mod erlang_existence_name;
mod erlang_imported_module;
mod is_erlang_arity;
mod match_by_file_path;
mod match_by_qualified_name;
mod match_class_method;
mod match_erlang_arity;
mod match_erlang_qualified;
mod match_go_qualified;

pub use match_by_file_path::match_by_file_path;
pub use match_by_qualified_name::match_by_qualified_name;
pub use erlang_arity_name::erlang_arity_name;
pub use erlang_existence_name::erlang_existence_name;
pub use match_erlang_arity::match_erlang_arity;
pub use match_class_method::match_class_method;
mod language;
pub use language::{ErlangResolver, FuzzyNames};
