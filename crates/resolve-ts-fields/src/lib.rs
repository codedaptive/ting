//! Ts fields for reference resolution.

mod match_ts_this_field_call;
mod ts_declared_method;
mod ts_field_call;
mod ts_field_through_bases;
mod ts_known_type_call;
mod ts_method_up_chain;
mod ts_named;
mod ts_named_type;
mod ts_own_method;
mod ts_this_field_parts;
mod ts_type_declared_in;

pub use match_ts_this_field_call::match_ts_this_field_call;
pub use ts_this_field_parts::ts_this_field_parts;
mod match_arkui_attribute;

mod language;
pub use language::ScriptResolver;
mod is_imported_module_receiver;
mod es5_prototype_method;
mod js_leading_identifier;
mod match_new_receiver_call;
use match_new_receiver_call::match_new_receiver_call;
mod new_receiver_class;
mod new_receiver_shape;
mod ts_imported_type_file;
use ts_imported_type_file::ts_imported_type_file;
mod ts_outside_type_declaration;
use ts_outside_type_declaration::ts_outside_type_declaration;
mod js_pin;
