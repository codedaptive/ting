use tool_orphans_fake::{node, FakeIo, FakeStore};
use tool_orphans_graph::RunState;
use tool_orphans_rules::{exclusion, implementation_of, indexed_holder, is_test, Exclusion, Implementation};

#[test]
fn test_names_and_entry_points_precede_ordinary_declarations() {
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut run = RunState::new(&store, &io);
    for (name, expected) in [("test_main", Exclusion::Test), ("main", Exclusion::Entry), ("work", Exclusion::Kept(None))] {
        let symbol = node("f", name, "function", "a.rs", 1, 2, "rust");
        assert_eq!(is_test(&mut run, &symbol).unwrap(), name == "test_main");
        assert_eq!(exclusion(&mut run, &symbol, &Default::default()).unwrap(), expected);
    }
}

#[test]
fn indexed_holder_stops_at_five_hops_and_handles_cycles() {
    for hops in [5, 6] {
        let mut store = FakeStore::default();
        let method = node("m", "run", "method", "a.rs", 3, 3, "rust");
        let start = node("0", "Worker", "struct", "a.rs", 1, 4, "rust");
        for i in 1..=hops {
            let id = i.to_string();
            store.nodes.push(node(&id, &id, "trait", "b.rs", i, i, "rust"));
            store.relate(&(i - 1).to_string(), &id, "extends");
            store.relate(&(i - 1).to_string(), "0", "implements");
        }
        store.nodes.push(node("req", "run", "method", "b.rs", hops, hops, "rust"));
        store.relate(&hops.to_string(), "req", "contains");
        let io = FakeIo::default();
        let mut run = RunState::new(&store, &io);
        run.containing.insert("m".into(), vec![start.clone()]);
        let holder = indexed_holder(&mut run, &method, &[start]).unwrap();
        assert_eq!(holder.is_some(), hops == 5);
        let expected = if hops == 5 { Implementation::Indexed } else { Implementation::Unproven(None) };
        assert_eq!(implementation_of(&mut run, &method, &Default::default()).unwrap(), expected);
    }
}
