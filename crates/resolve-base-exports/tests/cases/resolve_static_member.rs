//! `resolve_static_member`: `Container.member` on a named class import.

use resolve_base_exports::resolve_static_member;
use crate::fixtures::{decl, project};
use resolve_base_model::test_support::uref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

fn member(kind: NodeKind, name: &str, file: &str, line: u32) -> Node {
    let mut n = decl(kind, name, file, line, false);
    n.qualified_name = format!("Foo::{name}");
    n
}

fn class(file: &str) -> Node {
    let mut c = decl(NodeKind::Class, "Foo", file, 1, true);
    c.qualified_name = "Foo".into();
    c
}

#[test]
fn a_member_of_the_class_in_its_own_file() {
    let foo = class("a.ts");
    let ctx = project(
        &[("a.ts", ""), ("b.ts", "")],
        vec![
            foo.clone(),
            member(NodeKind::Method, "bar", "a.ts", 3),
            member(NodeKind::Method, "bar", "b.ts", 3),
        ],
    );
    let r = uref(
        "x",
        "Foo.bar",
        ReferenceKind::Edge(EdgeKind::Calls),
        "use.ts",
        Language::Typescript,
        1,
    );
    let found = resolve_static_member(&foo, &r, "Foo", &ctx).unwrap();
    assert_eq!(
        (found.name.as_str(), found.file_path.as_str()),
        ("bar", "a.ts")
    );
}

#[test]
fn a_call_prefers_a_callable_when_names_collide() {
    let foo = class("a.ts");
    let ctx = project(
        &[("a.ts", "")],
        vec![
            foo.clone(),
            member(NodeKind::Property, "bar", "a.ts", 2),
            member(NodeKind::Method, "bar", "a.ts", 3),
        ],
    );
    let call = uref(
        "x",
        "Foo.bar",
        ReferenceKind::Edge(EdgeKind::Calls),
        "use.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(
        resolve_static_member(&foo, &call, "Foo", &ctx)
            .unwrap()
            .kind,
        NodeKind::Method
    );
    let read = uref(
        "x",
        "Foo.bar",
        ReferenceKind::Edge(EdgeKind::References),
        "use.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(
        resolve_static_member(&foo, &read, "Foo", &ctx)
            .unwrap()
            .kind,
        NodeKind::Property
    );
}

#[test]
fn only_the_first_segment_after_the_receiver_names_the_member() {
    let foo = class("a.ts");
    let ctx = project(
        &[("a.ts", "")],
        vec![foo.clone(), member(NodeKind::Method, "bar", "a.ts", 3)],
    );
    let r = uref(
        "x",
        "Foo.bar.baz",
        ReferenceKind::Edge(EdgeKind::Calls),
        "use.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(
        resolve_static_member(&foo, &r, "Foo", &ctx).unwrap().name,
        "bar"
    );
}

#[test]
fn a_container_that_owns_no_members_or_a_missing_member_gives_none() {
    let function = decl(NodeKind::Function, "Foo", "a.ts", 1, true);
    let ctx = project(&[("a.ts", "")], vec![function.clone()]);
    let r = uref(
        "x",
        "Foo.bar",
        ReferenceKind::Edge(EdgeKind::Calls),
        "use.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(resolve_static_member(&function, &r, "Foo", &ctx), None);
    assert_eq!(resolve_static_member(&class("a.ts"), &r, "Foo", &ctx), None);
}
