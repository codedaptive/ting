// codechi:test rit
//! Whether a name is a method owner's.

use super::names_method_owner::names_method_owner;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn a_class_or_a_scala_object_owns_methods() {
    let rows = [
        (NodeKind::Class, Language::Java, true),
        (NodeKind::Module, Language::Scala, true),
        (NodeKind::Module, Language::Kotlin, false),
        (NodeKind::Trait, Language::Scala, false),
    ];
    for (kind, language, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_node(node("n", kind, "Foo", "Foo", "F", language, 1));
        assert_eq!(names_method_owner("Foo", &ctx), expected, "{kind:?} {language:?}");
    }
}
