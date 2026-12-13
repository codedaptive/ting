//! Standard methods for reference resolution.

mod csharp_std_method_name;
mod dart_std_method_name;
mod go_field_chain_call;
mod go_member_function_ref;
mod go_std_method_name;
mod go_typed_receiver_call;
mod is_std_method_name;
mod is_swift_std_name_kept;
mod js_builtin_methods;
mod kotlin_std_method_name;
mod match_go_package_value_call;
mod match_go_stdlib_named_local_call;
mod python_std_method_name;
mod ruby_std_method_name;
mod rust_std_method_name;
mod scala_std_method_name;
mod vbnet_std_method_name;

pub use go_field_chain_call::go_field_chain_call;
pub use go_member_function_ref::go_member_function_ref;
pub use go_std_method_name::go_std_method_name;
pub use go_typed_receiver_call::go_typed_receiver_call;
pub use is_std_method_name::is_std_method_name;
pub use is_swift_std_name_kept::is_swift_std_name_kept;
pub use js_builtin_methods::JS_BUILTIN_METHODS;
pub use match_go_package_value_call::match_go_package_value_call;
pub use match_go_stdlib_named_local_call::match_go_stdlib_named_local_call;
pub use rust_std_method_name::rust_std_method_name;
