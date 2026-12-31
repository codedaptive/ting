// codechi:test rit
//! Tests for implements_indexed.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::implements_indexed::implements_indexed;
use super::run_state::RunState;

#[test]
fn indexed_member_is_found_at_five_hops_but_not_six() {
    for (hops, expected) in [(5, true), (6, false)] {
        let mut store = FakeStore::default();
        let start = node("start", "Thing", "class", "a.ts", 1, 5, "typescript");
        let member = node("m", "run", "method", "a.ts", 2, 2, "typescript");
        let mut previous = "start".to_string();
        for i in 1..=hops {
            let next = format!("base{i}");
            store.nodes.push(node(&next, &next, "interface", "b.ts", i, i, "typescript"));
            store.conformances.insert(previous, vec![next.clone()]);
            previous = next;
        }
        store.members.insert(previous, ["run".to_string()].into_iter().collect());
        let io = FakeIo::default();
        let mut st = RunState::new(&store, &io);
        assert_eq!(implements_indexed(&mut st, &member, &[start]).unwrap(), expected, "{hops} hops");
    }
}
