//! Ts declarations for reference resolution.

mod is_ts_class_member;
mod is_ts_token_char;
mod ts_base_walk_depth;
mod ts_call_ends_statement;
mod ts_class_lines;
mod ts_class_methods;
mod ts_declaration_head;
mod ts_field_declaration;
mod ts_field_line;
mod ts_field_line_through_bases;
mod ts_field_memo;
mod ts_field_on_line;
mod ts_field_read;
mod ts_head_supertypes;
mod ts_imported_node;
mod ts_injects_instance;
mod ts_named_class;
mod ts_returns_its_argument;
mod ts_wrapper_returns_argument;

pub use is_ts_class_member::is_ts_class_member;
pub use ts_base_walk_depth::TS_BASE_WALK_DEPTH;
pub use ts_field_line::TsFieldLine;
pub use ts_field_line_through_bases::ts_field_line_through_bases;
pub use ts_field_memo::TsFieldMemo;
pub use ts_field_read::TsFieldRead;
pub use ts_head_supertypes::ts_head_supertypes;
pub use ts_imported_node::ts_imported_node;
pub use ts_injects_instance::TsInjector;
