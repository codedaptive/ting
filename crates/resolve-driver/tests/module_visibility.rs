//! Exact-name matching: eligibility filters, the single-candidate confidences, ranking and the ceiling.

use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_exact::match_by_exact_name;
use resolve_go_memo::GoMemo;
use resolve_name_memo::ExactNameMemo;

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 5)
}

fn func(id: &str, name: &str, file: &str, language: Language, line: u32) -> Node {
    node(
        id,
        NodeKind::Function,
        name,
        &format!("{file}::{name}"),
        file,
        language,
        line,
    )
}

#[test]
fn a_winner_in_a_sealed_module_is_rejected_without_promoting_a_runner_up() {
    let sealed = "import x from 'external';\nfunction helper() {}\n";
    let open = "import x from 'external';\nfunction helper() {}\nexport { helper };\n";
    let rows: [(&str, &str, bool, Option<&str>); 4] = [
        ("the one candidate, sealed", sealed, false, None),
        ("the one candidate, exporting", open, false, Some("near")),
        ("the best match, sealed", sealed, true, None),
        ("the best match, exporting", open, true, Some("near")),
    ];
    for (label, near_text, with_far, expected) in rows {
        let mut ctx = ::resolve_context_memory::MemoryContext::default();
        ctx.add_file("src/use.js", "function run(){ helper() }\n");
        ctx.add_file("src/near.js", near_text);
        ctx.add_node(func("near", "helper", "src/near.js", Language::Javascript, 2));
        if with_far {
            ctx.add_file("lib/far/other.js", "export function helper() {}\n");
            let mut far = func("far", "helper", "lib/far/other.js", Language::Javascript, 1);
            far.is_exported = Some(true);
            ctx.add_node(far);
        }
        let mut r = call("helper", "src/use.js", Language::Javascript);
        r.line = 1;
        r.column = 16;
        let got = match_by_exact_name(&r, &ctx, &[&resolve_ts_fields::ScriptResolver {
            swift: &Default::default(), exact: &Default::default(), imports: &Default::default(),
        }], &ExactNameMemo::default(), &GoMemo::default());
        assert_eq!(got.map(|m| m.target_node_id).as_deref(), expected, "{label}");
    }
}

#[test]
fn an_imports_reference_skips_a_sealed_module_candidate() {
    let mut ctx = ::resolve_context_memory::MemoryContext::default();
    ctx.add_file("play/test.js", "import x from 'external';\nconst vite = x();\n");
    ctx.add_node(node("local", NodeKind::Constant, "vite", "vite", "play/test.js", Language::Javascript, 2));
    let mut exported = node("pkg", NodeKind::Constant, "vite", "vite", "packages/vite/index.js", Language::Javascript, 1);
    exported.is_exported = Some(true);
    ctx.add_node(exported);
    let r = uref("caller", "vite", EdgeKind::Imports.into(), "play/other.js", Language::Javascript, 1);
    let got = match_by_exact_name(&r, &ctx, &[&resolve_ts_fields::ScriptResolver {
            swift: &Default::default(), exact: &Default::default(), imports: &Default::default(),
        }], &ExactNameMemo::default(), &GoMemo::default());
    assert_eq!(got.map(|m| m.target_node_id).as_deref(), Some("pkg"));
}
