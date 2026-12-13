//! Member types for reference resolution.

mod angle_arguments;
mod class_head_supertypes;
mod class_member_lines;
mod class_member_lines_shared;
mod class_member_type;
mod class_type_parameters;
mod head_type_arguments;
mod infer_member_receiver_type;
mod is_member_class_kind;
mod is_member_typed_language;
mod member_line_text;
mod member_type_through_hierarchy;
mod php_assigned_property_type;
mod php_property_type;
mod type_parameter_bound;
mod type_parameter_bound_in;

pub use class_head_supertypes::class_head_supertypes;
pub use class_member_lines::class_member_lines;
pub use class_member_type::class_member_type;
pub use class_type_parameters::class_type_parameters;
pub use infer_member_receiver_type::infer_member_receiver_type;
pub use is_member_typed_language::is_member_typed_language;
pub use php_property_type::php_property_type;
pub use type_parameter_bound::type_parameter_bound;
