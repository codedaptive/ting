//! Class calls for reference resolution.

mod class_strategy_method;
mod es5_prototype_method;
mod find_own_method;
mod inherited_class_method;
mod is_react_lifecycle_method;
mod is_vue_component_method;
mod js_file_assigns_member;
mod js_leading_identifier;
mod match_new_receiver_call;
mod new_receiver_class;
mod new_receiver_shape;
mod objc_receiver_call;
mod reachable_classes;
mod rust_shared_receiver_call;
mod ts_imported_type_file;
mod ts_outside_type_declaration;
mod typed_receiver_call;

pub use class_strategy_method::class_strategy_method;
pub use find_own_method::find_own_method;
pub use inherited_class_method::inherited_class_method;
pub use is_react_lifecycle_method::is_react_lifecycle_method;
pub use is_vue_component_method::is_vue_component_method;
pub use js_file_assigns_member::js_file_assigns_member;
pub use match_new_receiver_call::match_new_receiver_call;
pub use objc_receiver_call::objc_receiver_call;
pub use reachable_classes::reachable_classes;
pub use ts_imported_type_file::ts_imported_type_file;
pub use ts_outside_type_declaration::ts_outside_type_declaration;
pub use typed_receiver_call::typed_receiver_call;
