// codechi:test rit
//! `cpp_lacks_method`: a class with no bases, a standard-library base or known project bases surely lacks a method
//! it does not have; a class template, an unknown base, at any depth, or a base that is no type name leave it open.

use super::super::c_macro_rename_memo::CMacroRenameMemo;
use super::super::cpp_base_memo::CppBaseMemo;
use super::super::cpp_declared_memos::CppDeclaredMemos;
use super::super::cpp_includer_memo::CppIncluderMemo;
use super::super::cpp_macro_memo::CppMacroMemo;
use super::super::cpp_template_memo::CppTemplateMemo;
use super::super::cpp_using_memo::CppUsingMemo;
use super::cpp_lacks_method::cpp_lacks_method;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const FILE: &str = "src/classes.hpp";
const TEXT: &str = r#"#include <stdexcept>
namespace app {
class Plain {
};
class Error : public std::runtime_error {
};
class Hidden : public Missing {
};
class Child : public Plain {
};
class Deep : public Hidden {
};
template <typename T>
class Box {
};
class Odd : public decltype(make()) {
};
}
"#;

/// The classes of `TEXT` at their lines, all in namespace `app`.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, TEXT);
    for (id, start) in [("Plain", 3), ("Error", 5), ("Hidden", 7), ("Child", 9), ("Deep", 11), ("Box", 14), ("Odd", 16)] {
        let mut n = node(id, NodeKind::Class, id, &format!("app::{id}"), FILE, Language::Cpp, start);
        n.end_line = start + 1;
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_cpp_lacks_method() {
    let ctx = project();
    let (templates, usings, bases) = (CppTemplateMemo::default(), CppUsingMemo::default(), CppBaseMemo::default());
    let (renames, includers, macros) = (CMacroRenameMemo::default(), CppIncluderMemo::default(), CppMacroMemo::default());
    let imports = JsImportResolver::new();
    let memos = CppDeclaredMemos {
        templates: &templates,
        usings: &usings,
        bases: &bases,
        renames: &renames,
        includers: &includers,
        macros: &macros,
        imports: &imports,
    };
    let mut failures = Vec::new();
    for (row, class, want) in [
        ("no bases", "Plain", true),
        ("a standard-library base", "Error", true),
        ("a base the project does not declare", "Hidden", false),
        ("a known project base", "Child", true),
        ("a known base with an unknown base", "Deep", false),
        ("a class template", "Box", false),
        ("a base that is no type name", "Odd", false),
    ] {
        let Some(cls) = ctx.get_node_by_id(class) else {
            failures.push(format!("{row}: no class"));
            continue;
        };
        let got = cpp_lacks_method(&cls, &ctx, &memos);
        if got != want {
            failures.push(format!("{row}: got {got}, want {want}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
