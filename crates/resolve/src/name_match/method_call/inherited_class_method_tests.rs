// codechi:test zit
//! A method a supertype declares.

use super::inherited_class_method::inherited_class_method;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const FILE: &str = "class Root {
    func reset() {}
}
class Base: Root {
    func check() {}
}
class Leaf: Base {
    func own() {}
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_nearest_supertypes_method() {
    let ctx = swift_project(&[("Sources/A/T.swift", FILE)]);
    let leaf = node_at(&ctx, "Sources/A/T.swift", 7);
    let check = inherited_class_method(std::slice::from_ref(&leaf), "check", &ctx).expect("check");
    assert_eq!(check.qualified_name, "Base::check");
    let reset = inherited_class_method(std::slice::from_ref(&leaf), "reset", &ctx).expect("reset");
    assert_eq!(reset.qualified_name, "Root::reset");
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_classes_own_method_or_an_unknown_one_is_not_inherited() {
    let ctx = swift_project(&[("Sources/A/T.swift", FILE)]);
    let leaf = node_at(&ctx, "Sources/A/T.swift", 7);
    assert!(inherited_class_method(std::slice::from_ref(&leaf), "own", &ctx).is_none());
    assert!(inherited_class_method(std::slice::from_ref(&leaf), "gone", &ctx).is_none());
    assert!(inherited_class_method(&[], "check", &ctx).is_none());
}
