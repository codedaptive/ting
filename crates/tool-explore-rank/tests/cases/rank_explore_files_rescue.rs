use super::*;

/// Two named seeds, each referencing a type in a file of its own: (seed, seed file, type, type file).
const TIED: [(&str, &str, &str, &str); 2] = [
    ("fn_alpha", "src/alpha.ts", "ty_alpha", "src/alpha_shape.ts"),
    ("fn_beta", "src/beta.ts", "ty_beta", "src/beta_shape.ts"),
];

/// Both seeds belong to `tier_ids`; `tier_order` deliberately reverses that HashSet's iteration order so using
/// HashSet iteration for rescue fails regardless of its random order. Rescue follows first admission, matching the
/// pinned fork's insertion-ordered Set. Returns the project, gather, and rescued type files in seed order.
fn tied_rescue() -> (TestProject, ExploreGather, Vec<&'static str>) {
    let nodes: Vec<Node> = TIED
        .iter()
        .flat_map(|&(seed, seed_path, ty, ty_path)| {
            [func(seed, seed, seed_path), Node { kind: NodeKind::Interface, ..func(ty, ty, ty_path) }]
        })
        .collect();
    let edges: Vec<Edge> = TIED
        .iter()
        .map(|&(seed, _, ty, _)| Edge {
            source: seed.into(),
            target: ty.into(),
            kind: EdgeKind::References,
            metadata: None,
            line: None,
            column: None,
            provenance: None,
        })
        .collect();
    let files: Vec<_> = TIED
        .iter()
        .flat_map(|&(_, seed_path, _, ty_path)| [seed_path, ty_path])
        .map(|path| file_record(path, Language::Typescript, 1))
        .collect();
    let project = TestProject::with_rows("rank-tied-rescue", &nodes, &edges, &files, false);

    let tiers: HashSet<String> = TIED.iter().map(|t| t.0.to_string()).collect();
    let mut seeds: Vec<String> = tiers.iter().cloned().collect();
    seeds.reverse();
    let order: Vec<(&str, &str, &str, &str)> =
        seeds.iter().map(|seed| *TIED.iter().find(|t| t.0 == seed.as_str()).expect("a tied seed")).collect();
    let expected: Vec<&'static str> = order.iter().map(|t| t.3).collect();
    let mut subgraph = Subgraph::default();
    for &(seed, path, _, _) in &order {
        subgraph.insert(func(seed, seed, path));
    }
    subgraph.roots = seeds.clone();
    let gather = ExploreGather {
        query: String::new(),
        match_query: seeds.join(" "),
        subgraph,
        pinned: Vec::new(),
        unresolved_paths: Vec::new(),
        outside_paths: Vec::new(),
        anchors: Vec::new(),
        anchor_spans: HashMap::new(),
        set_aside_note: String::new(),
        exact_ids: HashSet::new(),
        named_ids: seeds.iter().cloned().collect(),
        tier_ids: tiers,
        tier_order: seeds.clone(),
        named_type_files: HashSet::new(),
        glue_ids: HashSet::new(),
        unresolved_names: Vec::new(),
        focus_dropped: false,
        low_confidence: false,
    };
    (project, gather, expected)
}

#[test]
fn tied_rescued_type_files_keep_the_seed_order_not_the_tier_set_order() {
    let (project, mut g, expected) = tied_rescue();
    let ranked = rank_explore_files(&project.open(), &mut g, &ExploreFlow::default(), None).expect("rank");
    let types: Vec<&str> =
        ranked.files.iter().map(|f| f.path.as_str()).filter(|path| expected.iter().any(|e| e == path)).collect();
    assert_eq!(types, expected);
}
