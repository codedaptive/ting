// codechi:test rit
//! The JVM type declarations of a name.

use super::jvm_type_decls::jvm_type_decls;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn keeps_jvm_types_only() {
    let mut ctx = MemoryContext::default();
    for (id, kind, language) in [
        ("java-class", NodeKind::Class, Language::Java),
        ("kotlin-interface", NodeKind::Interface, Language::Kotlin),
        ("scala-trait", NodeKind::Trait, Language::Scala),
        ("java-method", NodeKind::Method, Language::Java),
        ("swift-class", NodeKind::Class, Language::Swift),
    ] {
        ctx.add_node(node(id, kind, "Foo", "Foo", "F", language, 1));
    }
    let mut ids: Vec<String> = jvm_type_decls("Foo", &ctx).into_iter().map(|n| n.id).collect();
    ids.sort();
    assert_eq!(ids, ["java-class", "kotlin-interface", "scala-trait"]);
}
