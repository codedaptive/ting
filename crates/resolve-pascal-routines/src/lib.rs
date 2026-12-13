//! Pascal routines for reference resolution.

mod class_of_routine;
mod declared_in_routine;
mod declared_under_condition;
mod find_word;
mod is_class_kind;
mod line_text;
mod pascal_headers;
mod routine_header_at;
mod routine_keyword;
mod routine_type_verdict;
mod strip_generic_args;
mod yields_value;

pub use class_of_routine::class_of_routine;
pub use declared_in_routine::declared_in_routine;
pub use declared_under_condition::declared_under_condition;
pub use find_word::find_word;
pub use is_class_kind::is_class_kind;
pub use line_text::line_text;
pub use pascal_headers::pascal_headers;
pub use routine_keyword::routine_keyword;
pub use routine_type_verdict::routine_type_verdict;
pub use strip_generic_args::strip_generic_args;
pub use yields_value::yields_value;
