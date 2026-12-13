//! Standard methods for reference resolution.

mod csharp_std_method_name;
mod dart_std_method_name;
mod go_std_method_name;
mod is_std_method_name;
mod js_builtin_methods;
mod kotlin_std_method_name;
mod python_std_method_name;
mod ruby_std_method_name;
mod rust_std_method_name;
mod scala_std_method_name;
mod vbnet_std_method_name;

pub use go_std_method_name::go_std_method_name;
pub use is_std_method_name::is_std_method_name;
pub use js_builtin_methods::JS_BUILTIN_METHODS;
pub use rust_std_method_name::rust_std_method_name;
