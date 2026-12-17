// codechi:test zit
//! Candidate proximity and tie breaking.

use super::pick_closest_jvm_candidate::pick_closest_jvm_candidate;
use super::test_fixture::declaration;

#[test]
fn deepest_shared_directory_wins() {
    // Fork import-resolver.ts:2725-2742.
    let nodes = vec![declaration("far", "lib/other/Foo.kt", Some("expect")), declaration("near", "lib/src/a/Foo.kt", None)];
    assert_eq!(pick_closest_jvm_candidate(&nodes, "lib/src/a/Use.kt").id, "near");
}

#[test]
fn expect_wins_a_proximity_tie() {
    // Fork import-resolver.ts:2736-2743.
    let nodes = vec![declaration("actual", "lib/a/Foo.kt", Some("actual")), declaration("expect", "lib/b/Foo.kt", Some("expect"))];
    assert_eq!(pick_closest_jvm_candidate(&nodes, "lib/c/Use.kt").id, "expect");
}

#[test]
fn first_wins_an_unbroken_tie() {
    // Fork import-resolver.ts:2737-2747.
    let nodes = vec![declaration("first", "lib/a/Foo.kt", None), declaration("second", "lib/b/Foo.kt", None)];
    assert_eq!(pick_closest_jvm_candidate(&nodes, "lib/c/Use.kt").id, "first");
}
