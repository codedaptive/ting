//! `CppDeclaredMemos`: the resolver's memos a C or C++ declared-type lookup reads.

use resolve_cpp_headers::CMacroRenameMemo;
use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_headers::CppIncluderMemo;
use resolve_cpp_macros::CppMacroMemo;
use resolve_cpp_templates::CppTemplateMemo;
use crate::cpp_using_memo::CppUsingMemo;
use ::resolve_base::import_resolver::JsImportResolver;

/// What `match_cpp_declared_type` reads, borrowed from the resolver that owns it: template parameters by holder,
/// `using`s by file and the project's namespace aliases, class bases by class, macro renames by file, each file's
/// includers, the preprocessor walk of each translation unit, and the import resolver that finds the file an
/// `#include` names.
pub struct CppDeclaredMemos<'a> {
    pub templates: &'a CppTemplateMemo,
    pub usings: &'a CppUsingMemo,
    pub bases: &'a CppBaseMemo,
    pub renames: &'a CMacroRenameMemo,
    pub includers: &'a CppIncluderMemo,
    pub macros: &'a CppMacroMemo,
    pub imports: &'a JsImportResolver,
}
