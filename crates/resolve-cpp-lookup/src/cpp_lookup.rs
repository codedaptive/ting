//! `CppLookup`: what one C or C++ declared-type lookup reads, from where.

use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_headers::CppIncluderMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Node;

/// The site a declared type is written at and what its lookup reads (the fork's `CppNameSite` with `site.declared`,
/// cpp-supertypes.ts:208-233, and the `visible` it looks through): the graph, the resolver's memos of class bases and
/// of each file's includers, the import resolver that finds the file an `#include` names, the holder's file and the
/// reference's line, and which declarations code there can see.
pub struct CppLookup<'a> {
    pub ctx: &'a dyn ResolutionContext,
    pub bases: &'a CppBaseMemo,
    pub includers: &'a CppIncluderMemo,
    pub imports: &'a JsImportResolver,
    pub file: &'a str,
    pub line: u32,
    pub visible: &'a dyn Fn(&Node) -> bool,
}
