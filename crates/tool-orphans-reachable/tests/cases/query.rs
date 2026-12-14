use tool_orphans_fake::{edge, node, FakeIo, FakeStore};
use tool_orphans_reachable::reach::{find_reach, FolderShape};
use std::collections::HashSet;
use std::cell::RefCell;

#[test]
fn callers_outside_the_unit_include_nested_crates_and_files_without_a_unit() {
    let shape = FolderShape { sparse: false, has_base: false };
    for (target, caller, outside) in [
        ("a/x.rs", "a/y.rs", false),
        ("a/x.rs", "a/inner/y.rs", true),
        ("a/x.rs", "b/y.rs", true),
        ("a/x.rs", "tools/y.rs", true),
        ("tools/x.rs", "b/y.rs", true),
        ("tools/x.rs", "scripts/y.rs", false),
    ] {
        let asked = RefCell::new(HashSet::new());
        let unit = |file: &str| {
            assert!(asked.borrow_mut().insert(file.to_string()), "duplicate lookup for {file}");
            ["a/inner", "a", "b"].into_iter().find(|u| file.starts_with(&format!("{u}/"))).map(str::to_string)
        };
        let store = FakeStore {
            nodes: vec![node("f", "work", "function", target, 1, 2, "rust")],
            uses: vec![edge("g", "f", caller, target, "calls", 1, 1), edge("h", "f", caller, target, "calls", 2, 2)],
            ..Default::default()
        };
        let reach = find_reach(&store, &FakeIo::default(), &unit, "f", &shape).unwrap();
        assert!(reach.reached);
        assert_eq!(reach.by.len(), 2);
        assert_eq!(reach.from_outside, outside, "{target} from {caller}");
    }
}

#[test]
fn missing_symbol_has_no_reach_or_workspace_lookups() {
    let shape = FolderShape { sparse: false, has_base: false };
    let reach = find_reach(&FakeStore::default(), &FakeIo::default(), &|_| panic!("no target"), "absent", &shape).unwrap();
    assert!(!reach.reached && !reach.from_outside && reach.by.is_empty());
}
