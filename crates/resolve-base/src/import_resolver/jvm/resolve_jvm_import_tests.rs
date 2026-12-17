// codechi:test rit
//! Fully qualified Java and Kotlin imports.

use super::resolve_jvm_import::resolve_jvm_import;
use super::test_fixture::{declaration, reference};
use crate::test_support::{context_of, node};
use crate::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn kotlin_file(namespace: &str) -> Vec<Node> {
    vec![
        node("file", NodeKind::File, "Utils.kt", "Utils.kt", "src/Utils.kt", Language::Kotlin, 1),
        node("package", NodeKind::Namespace, namespace, namespace, "src/Utils.kt", Language::Kotlin, 1),
    ]
}

#[test]
fn java_fqn_resolves_class() {
    // Fork import-resolver.ts:2662-2673, 2690-2696.
    let mut foo = declaration("foo", "src/Foo.java", None);
    foo.language = Language::Java;
    let ctx = context_of(vec![foo]);
    let r = reference("com.acme.Foo", "src/Use.java", Language::Java);
    let found = resolve_jvm_import(&r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "foo");
    assert_eq!(found.confidence, 0.95);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

#[test]
fn kotlin_fqn_resolves_class() {
    // Fork import-resolver.ts:2662-2673, 2690-2696.
    let ctx = context_of(vec![declaration("foo", "src/Foo.kt", None)]);
    let r = reference("com.acme.Foo", "src/Use.kt", Language::Kotlin);
    let found = resolve_jvm_import(&r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "foo");
    assert_eq!(found.confidence, 0.95);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

#[test]
fn non_import_is_not_resolved() {
    // Fork import-resolver.ts:2662.
    let ctx = context_of(vec![declaration("foo", "src/Foo.java", None)]);
    let mut r = reference("com.acme.Foo", "src/Use.java", Language::Java);
    r.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(resolve_jvm_import(&r, &ctx).is_none());
}

#[test]
fn non_jvm_language_is_not_resolved() {
    // Fork import-resolver.ts:2663.
    let ctx = context_of(vec![declaration("foo", "src/Foo.kt", None)]);
    let r = reference("com.acme.Foo", "src/use.ts", Language::Typescript);
    assert!(resolve_jvm_import(&r, &ctx).is_none());
}

#[test]
fn missing_or_leading_dot_is_rejected() {
    // Fork import-resolver.ts:2665-2667. A node under the empty package (`::Foo`) is what an empty `pkg` would look
    // up, so only the `lastDot <= 0` guard keeps these names unresolved.
    let ctx = context_of(vec![node("foo", NodeKind::Class, "Foo", "::Foo", "src/Foo.java", Language::Java, 1)]);
    for name in ["Foo", ".Foo"] {
        assert!(resolve_jvm_import(&reference(name, "Use.java", Language::Java), &ctx).is_none(), "{name}");
    }
}

#[test]
fn literal_wildcard_is_not_resolved() {
    // Fork import-resolver.ts:2668-2671.
    let ctx = context_of(vec![node("wild", NodeKind::Class, "*", "com.acme::*", "a.kt", Language::Kotlin, 1)]);
    assert!(resolve_jvm_import(&reference("com.acme.*", "Use.java", Language::Java), &ctx).is_none());
}

#[test]
fn extractor_wildcard_without_qualified_node_is_not_resolved() {
    // Fork import-resolver.ts:2673-2677.
    let ctx = context_of(vec![declaration("foo", "src/Foo.java", None)]);
    assert!(resolve_jvm_import(&reference("com.acme", "Use.java", Language::Java), &ctx).is_none());
}

#[test]
fn java_kotlin_facade_resolves_its_package_file() {
    // Fork import-resolver.ts:2674-2681.
    let ctx = context_of(kotlin_file("p"));
    let found = resolve_jvm_import(&reference("p.UtilsKt", "Use.java", Language::Java), &ctx).unwrap();
    assert_eq!(found.target_node_id, "file");
    assert_eq!(found.confidence, 0.9);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

#[test]
fn java_kotlin_facade_rejects_different_package() {
    // Fork import-resolver.ts:2674-2681.
    let ctx = context_of(kotlin_file("other"));
    assert!(resolve_jvm_import(&reference("p.UtilsKt", "Use.java", Language::Java), &ctx).is_none());
}

#[test]
fn kotlin_does_not_resolve_java_facade_name() {
    // Fork import-resolver.ts:2674-2677.
    let ctx = context_of(kotlin_file("p"));
    assert!(resolve_jvm_import(&reference("p.UtilsKt", "Use.kt", Language::Kotlin), &ctx).is_none());
}
