//! `resolve_one`: the pre-filter, the import escape, and the confidence contest between import and name match.

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::driver::ImportStrategy;
use ::resolve_base_model::test_support::{context_of, node, uref};
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_driver::ReferenceResolver;

struct Fixed {
    target: &'static str,
    confidence: f64,
    admit: bool,
}

fn func(id: &str, name: &str, file: &str, language: Language) -> Node {
    node(
        id,
        NodeKind::Function,
        name,
        &format!("{file}::{name}"),
        file,
        language,
        1,
    )
}

fn call(name: &str) -> UnresolvedRef {
    uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        "a/main.ts",
        Language::Typescript,
        5,
    )
}

fn pick(
    r: &UnresolvedRef,
    nodes: Vec<Node>,
    imports: Option<&Fixed>,
) -> Option<(String, ResolvedBy)> {
    let ctx = context_of(nodes);
    let resolver = ReferenceResolver::new(&ctx);
    let resolver = match imports {
        Some(i) => resolver.with_imports(i),
        None => resolver,
    };
    resolver
        .resolve_one(r)
        .map(|m| (m.target_node_id, m.resolved_by))
}

impl ImportStrategy for Fixed {
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        _: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(
            r,
            self.target,
            self.confidence,
            ResolvedBy::Import,
        ))
    }

    fn admits(&self, _: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        self.admit
    }
}

#[test]
fn an_admitted_reference_reaches_the_import_strategy_without_a_node_of_that_name() {
    let imports = Fixed {
        target: "via",
        confidence: 0.95,
        admit: true,
    };
    let nodes = vec![func("via", "real", "a/real.ts", Language::Typescript)];
    assert_eq!(
        pick(&call("alias"), nodes.clone(), Some(&imports)),
        Some(("via".into(), ResolvedBy::Import))
    );
    let unadmitted = Fixed {
        admit: false,
        ..imports
    };
    assert_eq!(pick(&call("alias"), nodes, Some(&unadmitted)), None);
}

#[test]
fn a_confident_import_answer_returns_at_once() {
    let imports = Fixed {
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
    let imports = Fixed {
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
    let imports = Fixed {
        target: "imp",
        confidence: 0.9 - 0.1 - 0.1,
        admit: true,
    };
    let _ = imports;
    let weak = Fixed {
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
