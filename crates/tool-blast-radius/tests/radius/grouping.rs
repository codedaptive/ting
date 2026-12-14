use super::*;

#[test]
fn existing_parents_absorb_children_before_deeper_groups_and_top_level_groups_stay_separate() {
    let mut s = FakeStore::default();
    let mut paths = vec!["src/a.rs", "src/sub/b.rs", "deep/tree/one/c.rs", "a/f", "b/f", "c/f"];
    for path in paths.iter().chain(["d/f", "e/f", "f/f", "root.rs"].iter()) {
        s.nodes.push(node(path, path, "file", "L1-L2"));
    }
    let areas = |paths: &[&str]| {
        let diff = paths.iter().map(|p| changed(p)).collect();
        blast_radius(&store_over(&s), diff, "HEAD", None, false).unwrap().areas
    };
    let folded = areas(&paths);
    assert_eq!(folded.len(), 5);
    assert_eq!(folded[0].files, ["src/a.rs", "src/sub/b.rs"]);
    assert!(folded.iter().any(|a| a.key == "deep/tree/one/"));
    paths = vec!["a/f", "b/f", "c/f", "d/f", "e/f", "f/f", "root.rs"];
    assert_eq!(areas(&paths).len(), 7);
}

#[test]
fn areas_rank_by_modules_reached_before_file_count_then_label() {
    let mut s = FakeStore::default();
    let files = ["big/a.rs", "big/b.rs", "z/f.rs", "y/f.rs", "small/f.rs"];
    for file in files {
        s.nodes.push(node(file, file, "file", "L1-L2"));
    }
    s.nodes.push(node("consumer", "lib/s.rs", "function", "L1-L2"));
    s.edges.push(edge("consumer", "file:small/f.rs", false));
    let diff = files.iter().map(|p| changed(p)).collect();
    let report = blast_radius(&store_over(&s), diff, "HEAD", None, false).unwrap();
    let keys: Vec<_> = report.areas.iter().map(|a| a.key.as_str()).collect();
    assert_eq!(keys, ["small/", "big/", "y/", "z/"]);
}
