//! `match_cpp_receiver_call`: only calls are decided; a C call is decided only as a chain; a C++ receiver call's
//! "no project method" and a bare call's method of the caller's class pass through.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_cpp_headers::{CMacroRenameMemo, CppIncluderMemo};
use resolve_cpp_macros::CppMacroMemo;
use resolve_cpp_receiver::match_cpp_receiver_call;
use resolve_cpp_templates::{CppBaseMemo, CppTemplateMemo};
use resolve_cpp_using::{CppDeclaredMemos, CppUsingMemo};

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
fn resolves_match_cpp_receiver_call() {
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
