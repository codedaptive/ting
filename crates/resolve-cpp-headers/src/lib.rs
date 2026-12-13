//! Cpp headers for reference resolution.

mod c_macro_header_renames;
mod c_macro_rename_memo;
mod c_macro_rename_memo_clear;
mod c_macro_rename_memo_rename;
mod cpp_includer_memo;
mod cpp_includer_memo_clear;
mod cpp_includer_memo_includers;
mod defined_by_includer;
mod index_c_macro_renames;
mod is_c_header_file;

pub use c_macro_rename_memo::CMacroRenameMemo;
pub use cpp_includer_memo::CppIncluderMemo;
pub use defined_by_includer::defined_by_includer;
