//! Cpp templates for reference resolution.

mod collect_template_header;
mod cpp_base_clause;
mod cpp_base_memo;
mod cpp_base_memo_bases;
mod cpp_base_memo_clear;
mod cpp_class_named;
mod cpp_template_memo;
mod cpp_template_memo_clear;
mod cpp_template_memo_parameters;
mod is_cpp_class;
mod is_cpp_type;
mod template_parameters_around;

pub use cpp_base_clause::cpp_base_clause;
pub use cpp_base_memo::CppBaseMemo;
pub use cpp_template_memo::CppTemplateMemo;
pub use is_cpp_class::is_cpp_class;
pub use is_cpp_type::is_cpp_type;
