// codechi:test rit
//! Tests for member_check.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{edge, node, FakeStore};
use super::member_check::member_check;
use super::member_check_kind::MemberCheck;
use super::run_state::RunState;
use std::collections::HashMap;

#[test]
fn used_interface_makes_its_method_a_requirement() {
    let method = node("m", "area", "method", "a.ts", 2, 2, "typescript");
    let iface = node("i", "Shape", "interface", "a.ts", 1, 5, "typescript");
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    st.containing.insert("m".into(), vec![iface]);
    st.uses.insert("i".into(), vec![edge("caller", "i", "b.ts", "a.ts", "references", 1, 1)]);
    assert!(matches!(member_check(&mut st, &method, &HashMap::new()).unwrap(), MemberCheck::Implementation));
}

#[test]
fn external_requirements_are_recognized_or_returned_sorted_and_unique() {
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let container = node("c", "Thing", "struct", "a.rs", 1, 5, "rust");
    st.containing.insert("m".into(), vec![container]);
    let external = HashMap::from([("c".into(), vec!["z::Other".into(), "std::fmt::Display".into(), "x::Other".into()])]);
    let listed = node("m", "fmt", "method", "a.rs", 2, 2, "rust");
    assert!(matches!(member_check(&mut st, &listed, &external).unwrap(), MemberCheck::Implementation));
    let unlisted = node("m", "work", "method", "a.rs", 2, 2, "rust");
    match member_check(&mut st, &unlisted, &external).unwrap() {
        MemberCheck::Unproven(Some(refs)) => assert_eq!(refs, ["Display", "Other"]),
        _ => panic!("expected external conformance names"),
    }
}
