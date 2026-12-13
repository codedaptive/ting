//! C++ macro-defined methods (`cpp-macro-methods.ts`) and brace scopes (`cpp-brace-scopes.ts`) used by the
//! extractor and macro pass. UTF-16 offsets throughout, as in the fork.

mod methods;
pub use methods::append_cpp_macro_methods;
pub use methods::normalize_cpp_return_type;
