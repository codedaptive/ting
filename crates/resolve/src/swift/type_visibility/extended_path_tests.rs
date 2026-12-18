// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn only_an_extension_of_a_nested_type_has_a_path() {
    let ctx = swift_project(&[(
        A,
        "extension API . PackageController {\n}\n\n\n\nextension Foo {\n}\nclass Bar {\n}\n",
    )]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(
        t.extended_path(&node_at(&ctx, A, 1)).as_deref(),
        Some("API::PackageController")
    );
    assert_eq!(t.extended_path(&node_at(&ctx, A, 6)), None);
    assert_eq!(t.extended_path(&node_at(&ctx, A, 8)), None);
}

const CLOSE: &str = "extension T {\n}\nextension Other.T {\n}\n";

/// Fork wrong (fork `extendedPath` scans its node's line and the three after with an unanchored regex): a bare
/// `extension T {` with `extension Other.T {` within three lines reads the later one's path. The port keeps it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn fork_a_bare_extension_reads_a_nearby_extensions_path() {
    let ctx = swift_project(&[(A, CLOSE)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(
        t.extended_path(&node_at(&ctx, A, 1)).as_deref(),
        Some("Other::T")
    );
}

#[test]
#[ignore = "fork wrong: extendedPath reads the next extension's path within three lines; correct is the node's own (none)"]
fn correct_a_bare_extension_has_no_path_whatever_follows() {
    let ctx = swift_project(&[(A, CLOSE)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(t.extended_path(&node_at(&ctx, A, 1)), None);
}
