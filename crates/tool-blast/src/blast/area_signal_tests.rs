// codechi:test rit
use super::area_signal::area_signal;
use super::{Area, AreaTests};
use crate::test_support::node;
use std::collections::{BTreeSet, HashMap, HashSet};
use tool_support::queries_shared::BlastNode;

fn signal(nodes: &[BlastNode], sources: &[(&str, &str)], changed: &[&str]) -> Area {
    let in_degree = HashMap::from([
        ("f".to_string(), 1),
        ("g".to_string(), 4),
        ("T".to_string(), 99),
    ]);
    let mut test_sources: HashMap<String, BTreeSet<String>> = HashMap::new();
    for (target, path) in sources {
        test_sources
            .entry(target.to_string())
            .or_default()
            .insert(path.to_string());
    }
    let changed: HashSet<&str> = changed.iter().copied().collect();
    area_signal(
        "src/".into(),
        &[("src/b.rs", &[]), ("src/a.rs", nodes)],
        &in_degree,
        &test_sources,
        &changed,
    )
}

#[test]
fn reach_counts_behaviour_and_hubs_rank_behaviour_then_degree() {
    let nodes = [
        node("T", "src/a.rs", "interface", "L1-L2"),
        node("f", "src/a.rs", "function", "L3-L4"),
        node("g", "src/a.rs", "method", "L5-L6"),
    ];
    let a = signal(&nodes, &[("f", "tests/f.rs")], &[]);
    assert_eq!(a.seed_names, ["g", "f", "T"]);
    assert_eq!(a.label, "g");
    assert_eq!(a.key, "src/");
    assert_eq!(a.files, ["src/a.rs", "src/b.rs"]);
    assert_eq!((a.seeds, a.behavioural, a.reached), (3, 2, 1));
    assert_eq!(a.unreached, ["g"]);
    assert_eq!(a.test_files, ["tests/f.rs"]);
    assert_eq!(a.tests, AreaTests::Stale);
}

#[test]
fn a_changed_reaching_test_is_changed() {
    let a = signal(
        &[node("f", "src/a.rs", "function", "L1-L2")],
        &[("f", "tests/f.rs")],
        &["tests/f.rs"],
    );
    assert_eq!(a.changed_test_files, ["tests/f.rs"]);
    assert_eq!(a.tests, AreaTests::Changed);
}

#[test]
fn no_reaching_test_is_untested_and_no_behaviour_is_na() {
    assert_eq!(
        signal(&[node("f", "src/a.rs", "component", "L1-L2")], &[], &[]).tests,
        AreaTests::Untested
    );
    let types = signal(&[node("T", "src/a.rs", "interface", "L1-L2")], &[], &[]);
    assert_eq!(types.tests, AreaTests::Na);
    assert!(types.unreached.is_empty());
}

#[test]
fn equal_rank_falls_back_to_name_and_no_seeds_use_the_key() {
    let tied = [
        node("b", "src/a.rs", "function", "L1-L2"),
        node("a", "src/a.rs", "function", "L3-L4"),
    ];
    assert_eq!(signal(&tied, &[], &[]).seed_names, ["a", "b"]);
    assert_eq!(signal(&[], &[], &[]).label, "src/");
}
