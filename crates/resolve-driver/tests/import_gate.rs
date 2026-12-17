//! `resolve_one`: the pre-filter, the import escape, and the confidence contest between import and name match.

mod imports;
use imports::{call, func, pick};
use resolve_base_model::types::ResolvedBy;
use resolve_context_memory::BoundImport;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use shared_model::{Language, NodeKind, ReferenceKind};

#[test]
fn an_import_answer_in_another_code_family_is_gated_out() {
    let imports = BoundImport {
        file: "a/main.ts", local: "py",
        target: "py",
        confidence: 0.95,
        admit: true,
    };
    let nodes = vec![func("py", "py", "x/p.py", Language::Python)];
    assert_eq!(pick(&call("py"), nodes, Some(&imports)), None);
}

#[test]
fn a_function_ref_takes_a_function_from_the_import_strategy() {
    let imports = BoundImport {
        file: "a/main.ts", local: "handler",
        target: "imp",
        confidence: 0.95,
        admit: true,
    };
    let r = uref(
        "caller",
        "handler",
        ReferenceKind::FunctionRef,
        "a/main.ts",
        Language::Typescript,
        5,
    );
    let nodes = vec![func("imp", "handler", "x/i.ts", Language::Typescript)];
    assert_eq!(
        pick(&r, nodes, Some(&imports)),
        Some(("imp".into(), ResolvedBy::Import))
    );
}

#[test]
fn a_function_ref_whose_import_target_is_no_function_falls_back_to_the_function_matcher() {
    let imports = BoundImport {
        file: "a/main.ts", local: "handler",
        target: "k",
        confidence: 0.95,
        admit: true,
    };
    let r = uref(
        "caller",
        "handler",
        ReferenceKind::FunctionRef,
        "a/main.ts",
        Language::Typescript,
        5,
    );
    let konst = node(
        "k",
        NodeKind::Constant,
        "handler",
        "x::handler",
        "x/c.ts",
        Language::Typescript,
        1,
    );
    let nodes = vec![
        konst,
        func("f", "handler", "a/main.ts", Language::Typescript),
    ];
    assert_eq!(
        pick(&r, nodes, Some(&imports)),
        Some(("f".into(), ResolvedBy::FunctionRef))
    );
}
