use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use resolve_store_results::plan_chunks;

fn batch(paths: &[Option<&str>]) -> Vec<UnresolvedReference> {
    paths.iter().map(|path| UnresolvedReference {
        from_node_id: "source".into(),
        reference_name: "name".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 1,
        file_path: path.map(str::to_owned),
        language: None,
        candidates: None,
        row_id: None,
    }).collect()
}

#[test]
fn long_runs_split_only_between_sites() {
    let cases = [
        ("distinct sites", vec!["a"; 10], vec![], 3, vec![0..3, 3..6, 6..9, 9..10]),
        ("adjacent site", vec!["a"; 7], vec![(3, 2)], 3, vec![0..4, 4..7]),
        ("nonadjacent site", vec!["a"; 8], vec![(5, 1)], 3, vec![0..6, 6..8]),
        ("different names at a site", vec!["a"; 7], vec![(3, 2)], 3, vec![0..4, 4..7]),
        ("short run before long run", vec!["a", "a", "b", "b", "b", "b", "b"], vec![], 3, vec![0..3, 3..6, 6..7]),
    ];
    let mut failures = Vec::new();
    for (name, paths, same_sites, max, expected) in cases {
        let mut refs = batch(&paths.into_iter().map(Some).collect::<Vec<_>>());
        for (i, reference) in refs.iter_mut().enumerate() {
            reference.line = (i + 1).try_into().unwrap();
        }
        if name == "different names at a site" {
            refs[3].reference_name = "other".into();
        }
        for (index, original) in same_sites {
            refs[index].line = refs[original].line;
        }
        let actual = plan_chunks(&refs, max);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
