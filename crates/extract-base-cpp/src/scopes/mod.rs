//! The fork's `languages/cpp-brace-scopes.ts`: a C++ file's braces and namespaces read from its text, which the
//! macro-method pass uses to place an invocation (the kernel keeps its own copy for its walker, private to it).

mod directive_end;
mod namespace_head;
pub mod scan_cpp_brace_scopes;
pub use cpp_brace_scopes::CppBraceScopes;
pub(crate) use directive_end::directive_end;
pub(crate) use lexing::is_scan_blank;
pub(crate) use lexing::number_end;
pub(crate) use lexing::quoted_end;
pub(crate) use lexing::scope_paren_end;
pub(crate) use lexing::scope_word_end;
pub(crate) use lexing::skip_scope_blank;
pub(crate) use namespace_head::namespace_head;
pub use nested_intervals::NestedIntervals;
pub use scan_cpp_brace_scopes::scan_cpp_brace_scopes;
mod cpp_brace_scopes;
mod lexing;
mod nested_intervals;
