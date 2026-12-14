//! C++ method-head, brace-scope and text-scanning helpers.

pub mod methods;
pub mod scopes;
pub mod text;
pub use methods::strip_cpp_template_args;
pub use scopes::scan_cpp_brace_scopes;
pub use scopes::CppBraceScopes;
pub use scopes::NestedIntervals;
