//! A file's own function-like macros and where its code invokes them (the fork's `cppCodeScan`,
//! `cppMacroDirectives`, `cppMacroInvocations`, `liveMacro` and `expandCppMacro`), and the quick test that a file
//! may define a method with one.

mod cpp_code_scan;
mod cpp_macro_directives;
mod cpp_macro_invocations;
mod expand_cpp_macro;
mod definitions;
mod may_define_cpp_macro_methods;
mod comments;
pub(crate) use cpp_code_scan::cpp_code_scan;
pub(crate) use definitions::CppMacro;
pub(crate) use cpp_macro_directives::cpp_macro_directives;
pub(crate) use cpp_macro_invocations::cpp_macro_invocations;
pub(crate) use expand_cpp_macro::expand_cpp_macro;
pub(crate) use definitions::live_macro;
pub(crate) use definitions::MacroCall;
pub(crate) use may_define_cpp_macro_methods::may_define_cpp_macro_methods;
pub(crate) use comments::without_comments;
pub(crate) use comments::without_line_comment;
