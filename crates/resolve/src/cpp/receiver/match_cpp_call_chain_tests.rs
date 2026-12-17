// codechi:test rit
//! `match_cpp_call_chain`: an inner `Cls::f` call finds its callee by an exact or `::`-suffix qualified name with a
//! return type; the outer method must be on the class it returns, and a class that surely lacks it gives no edge.

use super::super::c_macro_rename_memo::CMacroRenameMemo;
use super::super::cpp_base_memo::CppBaseMemo;
use super::super::cpp_declared_memos::CppDeclaredMemos;
use super::super::cpp_includer_memo::CppIncluderMemo;
use super::super::cpp_macro_memo::CppMacroMemo;
use super::super::cpp_template_memo::CppTemplateMemo;
use super::super::cpp_using_memo::CppUsingMemo;
use super::match_cpp_call_chain::match_cpp_call_chain;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const FILE: &str = "src/factory.cpp";
const TEXT: &str = r#"namespace app {
class Widget {
public:
  void run() {}
};
class Gadget : public Hidden {
};
class Factory {
public:
  static Widget make() { return {}; }
  static void plain() {}
  static Gadget gadget() { return {}; }
};
}
void use() {
  app::Factory::make().run();
}
"#;

/// `app::Widget` with `run`, `app::Gadget` deriving from the undeclared `Hidden`, `app::Factory` with `make`
/// (returning `Widget`), `plain` (no return type) and `gadget` (returning `Gadget`), and the free function `use`.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, TEXT);
    for (id, kind, qualified, start, end, returns) in [
        ("widget", NodeKind::Class, "app::Widget", 2, 5, None),
        ("run", NodeKind::Method, "app::Widget::run", 4, 4, None),
        ("gadget_class", NodeKind::Class, "app::Gadget", 6, 7, None),
        ("factory", NodeKind::Class, "app::Factory", 8, 13, None),
        ("make", NodeKind::Method, "app::Factory::make", 10, 10, Some("Widget")),
        ("plain", NodeKind::Method, "app::Factory::plain", 11, 11, None),
        ("gadget", NodeKind::Method, "app::Factory::gadget", 12, 12, Some("Gadget")),
        ("use", NodeKind::Function, "use", 15, 17, None),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap_or(qualified), qualified, FILE, Language::Cpp, start);
        n.end_line = end;
        n.return_type = returns.map(str::to_owned);
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_match_cpp_call_chain() {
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
    for (row, name, want) in [
        ("callee named with less qualification", "Factory::make().run", Some(Some(("run", 0.85)))),
        ("callee named exactly", "app::Factory::make().run", Some(Some(("run", 0.85)))),
        ("callee named with more qualification", "top::app::Factory::make().run", Some(Some(("run", 0.85)))),
        ("another class's callee", "Other::make().run", None),
        ("callee with no return type", "Factory::plain().run", None),
        ("returned class surely lacks the method", "Factory::make().stop", Some(None)),
        ("returned class with an unknown base", "Factory::gadget().stop", None),
        ("no chain", "Factory::make", None),
    ] {
        let r = uref("use", name, EdgeKind::Calls.into(), FILE, Language::Cpp, 16);
        let got = match_cpp_call_chain(&r, &ctx, &memos).map(|found| found.map(|m| (m.target_node_id, m.confidence, m.resolved_by)));
        let want = want.map(|found| found.map(|(id, confidence)| (id.to_owned(), confidence, ResolvedBy::InstanceMethod)));
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
