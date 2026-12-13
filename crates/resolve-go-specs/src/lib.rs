//! Go specs for reference resolution.

mod go_assertion_bindings;
mod go_element_of;
mod go_node_lines;
mod go_signature_result_type;
mod go_struct_members_of;
mod go_struct_of;
mod go_type_params_at;
mod go_type_spec_of;
mod go_type_text_at;
mod go_typed;
mod go_value_depth;
mod is_go_array_text;

pub use go_assertion_bindings::go_assertion_bindings;
pub use go_element_of::go_element_of;
pub use go_node_lines::go_node_lines;
pub use go_signature_result_type::go_signature_result_type;
pub use go_struct_of::go_struct_of;
pub use go_type_spec_of::go_type_spec_of;
pub use go_type_text_at::go_type_text_at;
pub use go_typed::GoTyped;
pub use go_value_depth::GO_VALUE_DEPTH;
pub use is_go_array_text::is_go_array_text;
