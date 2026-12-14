//! `resolve_one`: the pre-filter, the import escape, and the confidence contest between import and name match.

mod imports;
use imports::{call, func, pick};
use resolve_base_model::types::ResolvedBy;
use resolve_context_memory::BoundImport;
use shared_model::Language;

#[test]
fn an_admitted_reference_reaches_the_import_strategy_without_a_node_of_that_name() {
    let imports = BoundImport {
        file: "a/main.ts", local: "alias",
        target: "via",
        confidence: 0.95,
        admit: true,
    };
    let nodes = vec![func("via", "real", "a/real.ts", Language::Typescript)];
    assert_eq!(
        pick(&call("alias"), nodes.clone(), Some(&imports)),
        Some(("via".into(), ResolvedBy::Import))
    );
    let unadmitted = BoundImport {
        admit: false,
        ..imports
    };
    assert_eq!(pick(&call("alias"), nodes, Some(&unadmitted)), None);
}

#[test]
fn a_confident_import_answer_returns_at_once() {
    let imports = BoundImport {
        file: "a/main.ts", local: "go",
        target: "imp",
        confidence: 0.9,
        admit: true,
    };
    let nodes = vec![
        func("imp", "imp", "x/i.ts", Language::Typescript),
        func("named", "go", "a/n.ts", Language::Typescript),
    ];
    assert_eq!(
        pick(&call("go"), nodes, Some(&imports)),
        Some(("imp".into(), ResolvedBy::Import))
    );
}

#[test]
fn a_weaker_import_answer_loses_to_a_stronger_name_match() {
    let imports = BoundImport {
        file: "a/main.ts", local: "go",
        target: "imp",
        confidence: 0.5,
        admit: true,
    };
    let nodes = vec![
        func("imp", "imp", "x/i.ts", Language::Typescript),
        func("named", "go", "a/n.ts", Language::Typescript),
    ];
    assert_eq!(
        pick(&call("go"), nodes, Some(&imports)),
        Some(("named".into(), ResolvedBy::ExactMatch))
    );
}

#[test]
fn a_tie_keeps_the_import_answer() {
    let weak = BoundImport {
        file: "a/main.ts", local: "go",
        target: "imp",
        confidence: 0.5,
        admit: true,
    };
    let nodes = vec![
        func("imp", "imp", "x/i.ts", Language::Typescript),
        func("named", "go", "a/n.ts", Language::Python),
    ];
    // the name match is a cross-language lone candidate: 0.5, dropped by the gate, so the import answer stands
    assert_eq!(
        pick(&call("go"), nodes, Some(&weak)),
        Some(("imp".into(), ResolvedBy::Import))
    );
}
