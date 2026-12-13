//! `resolve_one`: the pre-filter, the import escape, and the confidence contest between import and name match.

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::driver::ImportStrategy;
use ::resolve_base_model::test_support::{context_of, node, uref};
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};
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
fn an_import_answer_in_another_code_family_is_gated_out() {
    let imports = Fixed {
        target: "py",
        confidence: 0.95,
        admit: true,
    };
    let nodes = vec![func("py", "py", "x/p.py", Language::Python)];
    assert_eq!(pick(&call("py"), nodes, Some(&imports)), None);
}

#[test]
fn a_function_ref_takes_a_function_from_the_import_strategy() {
    let imports = Fixed {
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
    let imports = Fixed {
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
