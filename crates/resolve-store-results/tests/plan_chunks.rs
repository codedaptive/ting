use ::shared_model::{EdgeKind, ReferenceKind, UnresolvedReference};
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

#[test]
fn zero_size_and_missing_paths_preserve_sites() {
    assert!(plan_chunks(&[], 0).is_empty());
    let refs = batch(&[None, None, Some("a")]);
    assert_eq!(plan_chunks(&refs, 0), [0..2, 2..3]);
    assert_eq!(plan_chunks(&refs, 3), [0..3]);
}

#[test]
fn stats_add_totals_and_merge_each_method() {
    use resolve_base_model::types::ResolutionStats;
    use resolve_store_results::add_stats;
    let mut total = ResolutionStats::default();
    for method in ["import", "exact", "import"] {
        add_stats(&mut total, &ResolutionStats {
            total: 3, resolved: 2, unresolved: 1, by_method: [(method.into(), 2)].into(),
        });
    }
    add_stats(&mut total, &ResolutionStats::default());
    assert_eq!((total.total, total.resolved, total.unresolved), (9, 6, 3));
    assert_eq!(total.by_method, [("import".into(), 4), ("exact".into(), 2)].into());
}
