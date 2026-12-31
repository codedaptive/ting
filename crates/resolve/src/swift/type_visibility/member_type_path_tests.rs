// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn past_the_methods_around_it_and_none_at_the_top_level() {
    let ctx = swift_project(&[(
        A,
        "struct Receiver {\n    func restore() {\n        func local() {}\n    }\n    func plain() {}\n}\nfunc top() {}\n",
    )]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(
        t.member_type_path(&node_at(&ctx, A, 3)).as_deref(),
        Some("Receiver")
    );
    assert_eq!(
        t.member_type_path(&node_at(&ctx, A, 5)).as_deref(),
        Some("Receiver")
    );
    assert_eq!(t.member_type_path(&node_at(&ctx, A, 7)), None);
}
