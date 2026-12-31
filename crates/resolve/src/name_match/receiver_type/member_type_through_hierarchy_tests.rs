// codechi:test rit
//! A member's type through the class and its supertypes.

use super::member_type_through_hierarchy::member_type_through_hierarchy;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_classes_own_member_then_an_inherited_one() {
    let ctx = swift_project(&[(
        "Sources/A/T.swift",
        "class Base {\n    var cache: ImageCache!\n}\nclass Leaf: Base {\n    var own: Own!\n}\n",
    )]);
    let leaf = node_at(&ctx, "Sources/A/T.swift", 4);
    assert_eq!(
        member_type_through_hierarchy(&leaf, "own", &ctx).as_deref(),
        Some("Own")
    );
    assert_eq!(
        member_type_through_hierarchy(&leaf, "cache", &ctx).as_deref(),
        Some("ImageCache")
    );
    assert_eq!(member_type_through_hierarchy(&leaf, "none", &ctx), None);
}

fn kotlin(ctx: &mut MemoryContext, id: &str, name: &str, file: &str, text: &str) -> Node {
    ctx.add_file(file, text);
    let mut n = node(id, NodeKind::Class, name, name, file, Language::Kotlin, 1);
    n.end_line = text.lines().count() as u32;
    ctx.add_node(n.clone());
    n
}

#[test]
fn an_inherited_member_typed_by_a_type_parameter_is_the_given_argument_or_its_bound() {
    let mut ctx = MemoryContext::default();
    kotlin(
        &mut ctx,
        "it",
        "IntegrationTest",
        "a/IT.kt",
        "open class IntegrationTest<TFixture> {\n    val fixture: TFixture\n}\n",
    );
    kotlin(
        &mut ctx,
        "bt",
        "BoundTest",
        "a/BT.kt",
        "open class BoundTest<T : Ctx> {\n    val ctx: T\n}\n",
    );
    let q = kotlin(
        &mut ctx,
        "q",
        "Q",
        "a/Q.kt",
        "class Q : IntegrationTest<Fixtures.DbInit>() {\n}\n",
    );
    let b = kotlin(&mut ctx, "b", "B", "a/B.kt", "class B : BoundTest() {\n}\n");
    assert_eq!(
        member_type_through_hierarchy(&q, "fixture", &ctx).as_deref(),
        Some("DbInit")
    );
    assert_eq!(
        member_type_through_hierarchy(&b, "ctx", &ctx).as_deref(),
        Some("Ctx")
    );
}
