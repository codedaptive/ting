// codechi:test rit
//! `cpp_typed_receiver_method`: a member caller's receiver with the wrong operator falls to the type's last name, a
//! standard type, a capitalized undeclared one or a class that surely lacks the method has no project method, a class
//! with an unknown base and two namesake classes with the method decide nothing, an `auto` receiver takes its
//! initializer's class, and the depth guard stops the walk.

use super::super::c_macro_rename_memo::CMacroRenameMemo;
use super::super::cpp_base_memo::CppBaseMemo;
use super::super::cpp_declared_memos::CppDeclaredMemos;
use super::super::cpp_includer_memo::CppIncluderMemo;
use super::super::cpp_macro_memo::CppMacroMemo;
use super::super::cpp_template_memo::CppTemplateMemo;
use super::super::cpp_using_memo::CppUsingMemo;
use super::cpp_typed_receiver_method::cpp_typed_receiver_method;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const FILE: &str = "src/widget.cpp";
const TEXT: &str = r#"namespace app {
class Widget {
public:
  void run() {}
  Widget make() { return {}; }
  void member_calls() {
    Widget* p = this;
    p.run();
    std::string s;
    s.size();
    Missing m;
    m.go();
    widget_t w;
    w.go();
    auto made = make();
    made.run();
  }
};
}
namespace one {
class Twin {
public:
  void run() {}
};
}
namespace two {
class Twin {
public:
  void run() {}
};
}
class Gizmo : public Hidden {
};
void free_calls() {
  Twin t;
  t.run();
  auto u = std::make_unique<app::Widget>();
  u->run();
  auto v = app::Widget();
  v.run();
  app::Widget x;
  x.run();
  Gizmo g;
  g.go();
  x.stop();
}
"#;

/// `app::Widget` (with `run`, `make` returning `Widget` and `member_calls`), the two `Twin`s each with `run`,
/// `Gizmo` deriving from the undeclared `Hidden`, and the free function `free_calls`, at their lines in `TEXT`.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, TEXT);
    for (id, kind, qualified, start, end, returns) in [
        ("widget", NodeKind::Class, "app::Widget", 2, 18, None),
        ("run", NodeKind::Method, "app::Widget::run", 4, 4, None),
        ("make", NodeKind::Method, "app::Widget::make", 5, 5, Some("Widget")),
        ("member_calls", NodeKind::Method, "app::Widget::member_calls", 6, 17, None),
        ("twin_one", NodeKind::Class, "one::Twin", 21, 24, None),
        ("twin_one_run", NodeKind::Method, "one::Twin::run", 23, 23, None),
        ("twin_two", NodeKind::Class, "two::Twin", 27, 30, None),
        ("twin_two_run", NodeKind::Method, "two::Twin::run", 29, 29, None),
        ("gizmo", NodeKind::Class, "Gizmo", 32, 33, None),
        ("free_calls", NodeKind::Function, "free_calls", 34, 46, None),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap_or(qualified), qualified, FILE, Language::Cpp, start);
        n.end_line = end;
        n.return_type = returns.map(str::to_owned);
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_cpp_typed_receiver_method() {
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
    for (row, caller, receiver, method, line, depth, want) in [
        ("`.` on a `*` receiver falls to the type's name", "member_calls", "p", "run", 8, 0, Some(Some("run"))),
        ("a standard-library type in a member caller", "member_calls", "s", "size", 10, 0, Some(None)),
        ("a capitalized type no class declares", "member_calls", "m", "go", 12, 0, Some(None)),
        ("a lowercase type no class declares", "member_calls", "w", "go", 14, 0, None),
        ("auto from a bare call of the caller's class", "member_calls", "made", "run", 16, 0, Some(Some("run"))),
        ("two namesake classes both with the method", "free_calls", "t", "run", 36, 0, None),
        ("auto from std::make_unique<T>", "free_calls", "u", "run", 38, 0, Some(Some("run"))),
        ("auto from a qualified construction", "free_calls", "v", "run", 40, 0, Some(Some("run"))),
        ("a declared class found by lookup", "free_calls", "x", "run", 42, 0, Some(Some("run"))),
        ("past the depth guard", "free_calls", "x", "run", 42, 4, None),
        ("a class with an unknown base may still have it: undecided", "free_calls", "g", "go", 44, 0, None),
        ("a class that surely lacks it", "free_calls", "x", "stop", 45, 0, Some(None)),
    ] {
        let mut r = uref(caller, &format!("{receiver}.{method}"), EdgeKind::Calls.into(), FILE, Language::Cpp, line);
        let call = TEXT.lines().nth(line as usize - 1).unwrap_or_default();
        r.column = u32::try_from(call.find(&format!("{receiver}.")).or_else(|| call.find(&format!("{receiver}->"))).unwrap_or(0)).unwrap_or(0);
        let got = cpp_typed_receiver_method(receiver, method, &r, &ctx, &memos, depth).map(|found| found.map(|n| n.id));
        let want = want.map(|found| found.map(str::to_owned));
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
