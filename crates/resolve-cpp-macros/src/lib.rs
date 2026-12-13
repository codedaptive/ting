//! Cpp macros for reference resolution.

mod cpp_macro_memo;
mod cpp_macro_memo_clear;
mod cpp_macro_memo_defined_at;
mod cpp_macro_memo_include;
mod cpp_macro_memo_summary;
mod directive_lines;
mod macro_directive_calls_itself;
mod macro_directive_event;
mod macro_directive_guards_itself;
mod macro_timeline;
mod macro_truth;
mod macro_walk;
mod macro_walk_branch;
mod macro_walk_condition;
mod macro_walk_define;
mod macro_walk_definition;
mod macro_walk_scan;
mod macro_walk_translation_unit;
mod macro_walk_visit;

pub use cpp_macro_memo::CppMacroMemo;
pub use directive_lines::directive_lines;
