mod support;
use support::Stub;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use shared_model::{Node, ReferenceKind, EdgeKind};
use resolve_framework_api::{FrameworkResolver, FrameworkExtractionResult};
use resolve_frameworks::extract_frameworks;
use ::resolve_base_model::context::ResolutionContext;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use ::shared_model::{Language, NodeKind};
use std::{panic::AssertUnwindSafe, sync::Arc};

#[test]
fn extraction_uses_languages_not_resolve_languages_and_keeps_reference_identity_order() {
    let first = reference("first");
    let second = reference("second");
    let items: Vec<Arc<dyn FrameworkResolver>> = vec![
        Arc::new(Stub {
            languages: Some(vec![Language::Swift]),
            resolving: Some(vec![]),
            references: vec![first.clone()],
            ..Default::default()
        }),
        Arc::new(Stub {
            references: vec![second.clone()],
            ..Default::default()
        }),
        Arc::new(Stub {
            languages: Some(vec![]),
            references: vec![reference("excluded")],
            ..Default::default()
        }),
    ];
    assert_eq!(
        extract_frameworks("App/Caller.swift", "", Language::Swift, &items).references,
        [first, second]
    );
}

#[derive(Clone, Copy)]
enum PanicPayload {
    Message,
    OwnedString,
    NonString,
}

struct PanickingResolver(PanicPayload);

impl FrameworkResolver for PanickingResolver {
    fn name(&self) -> &str {
        "B"
    }

    fn detect(&self, _ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(true)
    }

    fn resolve(
        &self,
        _r: &UnresolvedRef,
        _ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        None
    }

    fn extract(&self, _file: &str, _content: &str) -> FrameworkExtractionResult {
        match self.0 {
            PanicPayload::Message => panic!("B broke"),
            PanicPayload::OwnedString => std::panic::panic_any(String::from("B broke owned")),
            PanicPayload::NonString => std::panic::panic_any(42_i32),
        }
    }
}

fn assert_extraction_survives_panic(payload: PanicPayload, message: &str) {
    let a = target("A", NodeKind::Function, "App/Caller.swift");
    let c = target("C", NodeKind::Function, "App/Caller.swift");
    let a_ref = reference("A");
    let c_ref = reference("C");
    let items: Vec<Arc<dyn FrameworkResolver>> = vec![
        Arc::new(Stub {
            name: "A",
            nodes: vec![a.clone()],
            references: vec![a_ref.clone()],
            ..Default::default()
        }),
        Arc::new(PanickingResolver(payload)),
        Arc::new(Stub {
            name: "C",
            nodes: vec![c.clone()],
            references: vec![c_ref.clone()],
            ..Default::default()
        }),
    ];
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| {
        extract_frameworks("App/Caller.swift", "", Language::Swift, &items)
    }));
    assert!(outcome.is_ok(), "a panicking framework must not abort extraction");
    let result = outcome.ok().unwrap();
    assert_eq!(result.nodes, [a, c]);
    assert_eq!(result.references, [a_ref, c_ref]);
    assert_eq!(result.failures, [("B".into(), message.into())]);
}

#[test]
fn extract_frameworks_preserves_contributions_after_string_panic() {
    assert_extraction_survives_panic(PanicPayload::Message, "B broke");
}

#[test]
fn extract_frameworks_preserves_contributions_after_owned_string_panic() {
    assert_extraction_survives_panic(PanicPayload::OwnedString, "B broke owned");
}

#[test]
fn extract_frameworks_preserves_contributions_after_non_string_panic() {
    assert_extraction_survives_panic(PanicPayload::NonString, "panic");
}

fn reference(name: &str) -> UnresolvedRef {
    uref(
        "caller",
        name,
        ReferenceKind::Edge(EdgeKind::References),
        "App/Caller.swift",
        Language::Swift,
        3,
    )
}

fn target(name: &str, kind: NodeKind, file: &str) -> Node {
    node(
        &format!("{file}:{name}"),
        kind,
        name,
        name,
        file,
        Language::Swift,
        1,
    )
}
