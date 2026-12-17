//! Function-as-value references: functions only (methods too outside the bare-function languages), the same file
//! first, unique-or-drop across files.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_resolver::JsImportResolver;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{Language, Node, NodeKind, ReferenceKind};
use resolve_callbacks::resolve_function_ref;
use resolve_go_memo::GoMemo;

fn fref(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref(
        "registrar",
        name,
        ReferenceKind::FunctionRef,
        file,
        language,
        7,
    )
}

fn at(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified: &str,
    file: &str,
    language: Language,
    line: u32,
) -> Node {
    node(id, kind, name, qualified, file, language, line)
}

fn pick(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    resolve_function_ref(r, &context_of(nodes), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.confidence))
}

fn lexical_ref(name: &str, file: &str, language: Language, line: u32) -> UnresolvedRef {
    uref(
        "registrar",
        name,
        ReferenceKind::FunctionRef,
        file,
        language,
        line,
    )
}

#[test]
fn a_member_pointer_resolves_on_its_scope() {
    let nodes = vec![
        at(
            "w",
            NodeKind::Method,
            "on_click",
            "ui.cc::Widget::on_click",
            "ui.cc",
            Language::Cpp,
            3,
        ),
        at(
            "o",
            NodeKind::Method,
            "on_click",
            "ui.cc::Other::on_click",
            "ui.cc",
            Language::Cpp,
            9,
        ),
    ];
    assert_eq!(
        pick(
            &fref("Widget::on_click", "a.cc", Language::Cpp),
            nodes.clone()
        ),
        Some(("w".into(), 0.9))
    );
    assert_eq!(
        pick(&fref("Nope::on_click", "a.cc", Language::Cpp), nodes),
        None
    );
}

#[test]
fn an_out_of_repo_import_leaves_the_same_file_function_value_answer() {
    // Fork name-matcher.ts:1662-1698: the out-of-repo guard refuses only the lone cross-file answer; a same-file
    // function still answers (0.95). The declared and undeclared package rows are the integration test's
    // (js_over_links::zit_function_value_from_package_is_not_a_project_function).
    let rows: [(&str, &str, Option<(&str, f64)>); 1] = [
        ("import { noop } from 'lodash';\nfunction noop() {}\nrun(p => p.then(noop));\n", "src/use.js", Some(("local", 0.95))),
    ];
    for (source, file, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", r#"{"dependencies":{"lodash":"*"}}"#);
        ctx.add_file(file, source);
        ctx.add_file("src/stub.js", "export function noop() {}\n");
        ctx.add_node(at("stub", NodeKind::Function, "noop", "noop", "src/stub.js", Language::Javascript, 1));
        if source.contains("function noop") {
            ctx.add_node(at("local", NodeKind::Function, "noop", "noop", file, Language::Javascript, 2));
        }
        let r = lexical_ref("noop", file, Language::Javascript, 2);
        let found = resolve_function_ref(&r, &ctx, &GoMemo::default(), &JsImportResolver::new());
        assert_eq!(found.map(|m| (m.target_node_id, m.confidence)), expected.map(|(id, c)| (id.to_string(), c)), "{source}");
    }
}
