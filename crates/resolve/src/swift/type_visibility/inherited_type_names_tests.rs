// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn transitively_and_a_cycle_ends() {
    let ctx = swift_project(&[(
        "A.swift",
        "class A: B {}\nclass B: C, P {}\nprotocol P {}\nclass X: Y {}\nclass Y: X {}\n",
    )]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let names = |n: &str| {
        t.inherited_type_names(n)
            .iter()
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(names("A"), ["B", "C", "P"]);
    assert_eq!(names("X"), ["Y"]);
    assert!(names("P").is_empty());
}
