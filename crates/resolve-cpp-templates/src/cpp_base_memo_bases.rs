//! `CppBaseMemo::bases`.

use std::rc::Rc;
use std::sync::LazyLock;

use crate::cpp_base_clause::cpp_base_clause;
use crate::cpp_base_memo::CppBaseMemo;
use crate::cpp_class_named::cpp_class_named;
use resolve_cpp_syntax::cpp_parent_scope;
use resolve_cpp_syntax::cpp_scopes_within;
use resolve_cpp_syntax::cpp_type_segments;
use crate::is_cpp_class::is_cpp_class;
use resolve_cpp_syntax::split_cpp_top_level;
use resolve_base_model::context::{file_lines, ResolutionContext};
use regex::Regex;

/// The access and `virtual` words a base clause writes before a base, each read as a space (fork `baseClassesOf`,
/// cpp-type-aliases.ts:541). `\b` is ASCII, as JavaScript's is.
static ACCESS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)(?:public|protected|private|virtual)(?-u:\b)").ok());

/// The qualified names of the classes `cls` derives from, each once, in the order its declarations' base clauses
/// write them, each looked up as a class from the scope `cls` is declared in (`::Base` from the global scope alone).
/// A base the project declares no class of, and `cls` itself, are left out (fork `baseClassesOf`,
/// cpp-type-aliases.ts:520-549).
fn bases_of(cls: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let Some(access) = ACCESS.as_ref() else {
        return Vec::new();
    };
    let around = cpp_scopes_within(cpp_parent_scope(cls));
    let global = [String::new()];
    let mut bases = Vec::new();
    for decl in ctx.get_nodes_by_qualified_name(cls).iter().filter(|n| is_cpp_class(n)) {
        let lines = file_lines(ctx, &decl.file_path);
        let Some(clause) = lines.and_then(|lines| cpp_base_clause(decl, &lines)) else {
            continue;
        };
        for part in split_cpp_top_level(&clause) {
            let Some((names, at_global)) = cpp_type_segments(&access.replace_all(part, " ")) else {
                continue;
            };
            let scopes: &[String] = if at_global { &global } else { &around };
            let base = cpp_class_named(&names, scopes, ctx);
            if let Some(base) = base.filter(|b| b != cls && !bases.contains(b)) {
                bases.push(base);
            }
        }
    }
    bases
}

impl CppBaseMemo {
    /// `bases_of(cls, ctx)`, read on the first ask for `cls` and kept.
    pub fn bases(&self, cls: &str, ctx: &dyn ResolutionContext) -> Rc<[String]> {
        if let Some(hit) = self.by_class.borrow().get(cls) {
            return Rc::clone(hit);
        }
        let found: Rc<[String]> = bases_of(cls, ctx).into();
        self.by_class.borrow_mut().insert(cls.to_owned(), Rc::clone(&found));
        found
    }
}
