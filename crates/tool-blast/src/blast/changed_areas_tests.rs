// codechi:test rit
use super::changed_areas::changed_areas;
use super::AreaTests;
use crate::test_support::{changed, hit, module, node, FakeStore};
use tool_support::queries_shared::BlastNode;

fn seeds(paths: &[&str]) -> Vec<(String, Vec<BlastNode>)> {
    paths.iter().map(|p| (p.to_string(), vec![])).collect()
}

#[test]
fn areas_order_by_reach_then_size_then_label() {
    let mut reached = module("m", vec![hit("h", "lib/h.rs")]);
    reached.from = vec!["z/a.rs".into()];
    let files = seeds(&["x/a.rs", "y/a.rs", "y/b.rs", "z/a.rs", "w/a.rs"]);
    let areas = changed_areas(&FakeStore::default(), &[], &files, &[reached]).unwrap();
    let keys: Vec<&str> = areas.iter().map(|a| a.key.as_str()).collect();
    assert_eq!(keys, ["z/", "y/", "w/", "x/"]);
    assert_eq!(areas[1].files, ["y/a.rs", "y/b.rs"]);
}

#[test]
fn changed_test_files_make_no_area_and_mark_the_signal() {
    let mut s = FakeStore::default();
    s.incoming.insert(
        "f".into(),
        ["src/f_test.go".to_string(), "src/g.rs".to_string()]
            .into_iter()
            .collect(),
    );
    let files = vec![
        (
            "src/f.rs".to_string(),
            vec![node("f", "src/f.rs", "function", "L1-L2")],
        ),
        ("src/f_test.go".to_string(), vec![]),
    ];
    let areas = changed_areas(
        &s,
        &[changed("src/f.rs"), changed("src/f_test.go")],
        &files,
        &[],
    )
    .unwrap();
    assert_eq!(areas.len(), 1);
    assert_eq!(areas[0].files, ["src/f.rs"]);
    assert_eq!(areas[0].test_files, ["src/f_test.go"]);
    assert_eq!(areas[0].changed_test_files, ["src/f_test.go"]);
    assert_eq!(areas[0].tests, AreaTests::Changed);
}

#[test]
fn more_than_five_directories_fold_to_five_areas() {
    let files = seeds(&[
        "s/a/f.rs", "s/b/f.rs", "s/c/f.rs", "s/d/f.rs", "s/e/f.rs", "s/g/f.rs",
    ]);
    let areas = changed_areas(&FakeStore::default(), &[], &files, &[]).unwrap();
    assert_eq!(areas.len(), 5);
}
