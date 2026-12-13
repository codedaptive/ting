//! The fork's `languages/cpp-macro-methods.ts`: C++ methods a file's own function-like macros define, minted where
//! the file invokes them.

mod append_cpp_macro_methods;
mod names;
mod cpp_macro_methods;
mod heads;
mod lex;
mod macros;
pub use append_cpp_macro_methods::append_cpp_macro_methods;
pub use heads::normalize_cpp_return_type;
pub(crate) use names::compose_qualified_name;
pub(crate) use cpp_macro_methods::cpp_macro_methods;
pub(crate) use names::macro_method_id;
