// codechi:test rit
//! `match_cpp_receiver_call`: only calls are decided; a C call is decided only as a chain; a C++ receiver call's
//! "no project method" and a bare call's method of the caller's class pass through.

use super::super::c_macro_rename_memo::CMacroRenameMemo;
use super::super::cpp_base_memo::CppBaseMemo;
use super::super::cpp_declared_memos::CppDeclaredMemos;
use super::super::cpp_includer_memo::CppIncluderMemo;
use super::super::cpp_macro_memo::CppMacroMemo;
use super::super::cpp_template_memo::CppTemplateMemo;
use super::super::cpp_using_memo::CppUsingMemo;
use super::match_cpp_receiver_call::match_cpp_receiver_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const C_FILE: &str = "lib/widget.h";
const C_TEXT: &str = "struct Widget {\n  void run();\n};\nWidget Factory::make();\nvoid use(void) {\n  Factory::make().run();\n  w.run();\n  run();\n}\n";
const CPP_FILE: &str = "src/box.cpp";
const CPP_TEXT: &str = r#"namespace app {
class Box {
public:
  void open() {}
  void show() {
    std::string s;
    s.size();
    open();
  }
};
}
"#;

/// A C header's `Widget` (with `run`), `Factory::make` (returning `Widget`) and `use`; a C++ file's `app::Box` with
/// `open` and `show`.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(C_FILE, C_TEXT);
    ctx.add_file(CPP_FILE, CPP_TEXT);
    for (id, kind, qualified, file, language, start, end, returns) in [
        ("widget", NodeKind::Struct, "Widget", C_FILE, Language::C, 1, 3, None),
        ("run", NodeKind::Method, "Widget::run", C_FILE, Language::C, 2, 2, None),
        ("make", NodeKind::Function, "Factory::make", C_FILE, Language::C, 4, 4, Some("Widget")),
        ("use", NodeKind::Function, "use", C_FILE, Language::C, 5, 9, None),
        ("box", NodeKind::Class, "app::Box", CPP_FILE, Language::Cpp, 2, 10, None),
        ("open", NodeKind::Method, "app::Box::open", CPP_FILE, Language::Cpp, 4, 4, None),
        ("show", NodeKind::Method, "app::Box::show", CPP_FILE, Language::Cpp, 5, 9, None),
    ] {
        let mut n = node(id, kind, qualified.rsplit("::").next().unwrap_or(qualified), qualified, file, language, start);
        n.end_line = end;
        n.return_type = returns.map(str::to_owned);
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_match_cpp_receiver_call() {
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
    let (calls, references) = (EdgeKind::Calls, EdgeKind::References);
    let mut failures = Vec::new();
    for (row, from, name, kind, file, language, line, want) in [
        ("a C chain", "use", "Factory::make().run", calls, C_FILE, Language::C, 6, Some(Some(("run", 0.85)))),
        ("a C receiver call", "use", "w.run", calls, C_FILE, Language::C, 7, None),
        ("a C bare call", "use", "run", calls, C_FILE, Language::C, 8, None),
        ("a C++ call on a standard type", "show", "s.size", calls, CPP_FILE, Language::Cpp, 7, Some(None)),
        ("the same name as no call", "show", "s.size", references, CPP_FILE, Language::Cpp, 7, None),
        ("a C++ bare call of the caller's class", "show", "open", calls, CPP_FILE, Language::Cpp, 8, Some(Some(("open", 0.9)))),
        ("a C++ name of neither shape", "show", "app::open", calls, CPP_FILE, Language::Cpp, 8, None),
    ] {
        let mut r = uref(from, name, kind.into(), file, language, line);
        r.column = 4;
        let got = match_cpp_receiver_call(&r, &ctx, &memos).map(|found| found.map(|m| (m.target_node_id, m.confidence, m.resolved_by)));
        let want = want.map(|found| found.map(|(id, confidence)| (id.to_owned(), confidence, ResolvedBy::InstanceMethod)));
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
