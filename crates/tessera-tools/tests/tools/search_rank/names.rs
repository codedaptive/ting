use super::*;

pub(super) fn rit_exact_names_fold_ascii_case_only() {
    let mut nodes: Vec<Node> = (0..300)
        .map(|i| {
            sym(
                &format!("filler-{i}"),
                K::Function,
                &format!("filler{i}Symbol"),
                "q",
                &format!("src/pkg{}/f{i}.ts", i % 7),
            )
        })
        .collect();
    nodes.push(sym(
        "hr-1",
        K::Function,
        "handleRequest",
        "handleRequest",
        "src/server/router.ts",
    ));
    nodes.push(sym(
        "hr-2",
        K::Function,
        "HandleRequest",
        "HandleRequest",
        "src/server/legacy.ts",
    ));
    nodes.push(sym(
        "uni-2",
        K::Function,
        "Ünïcodeloader",
        "Ünïcodeloader",
        "src/i18n/b.ts",
    ));
    let mut index = SearchIndex::new("rank-lower-name", &nodes, true);
    let found: Vec<String> = index
        .search("HandleRequest", &SearchOptions::default())
        .into_iter()
        .map(|r| r.node.id)
        .collect();
    assert!(found.contains(&"hr-1".to_string()) && found.contains(&"hr-2".to_string()));
    index.catalog.refresh(&index.store, &index.store).unwrap();
    let supplement = |query: &str, catalog| {
        let mut results = vec![Candidate {
            id: "seed".into(),
            score: 1.0,
        }];
        exact_name_supplement(catalog, query, &CandidateFilters::default(), &mut results);
        results
            .into_iter()
            .skip(1)
            .map(|c| c.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(supplement("ÜnïcodeLOADER", &index.catalog), ["uni-2"]);
    assert!(supplement("ünïcodeloader", &index.catalog).is_empty());
}

pub(super) fn rit_without_a_sidecar_the_search_is_like_then_fuzzy() {
    let nodes = file_with("src/auth.ts", &strings(&["signInWithGoogle", "getUser"]));
    let mut index = SearchIndex::new("rank-no-fts", &nodes, false);
    assert!(index.reader.is_none());
    assert_eq!(index.names("signIn", 10, 0), ["signInWithGoogle"]);
    assert_eq!(index.names("getUsre", 10, 0), ["getUser"]);
    assert!(index.names("x", 10, 0).is_empty());
}

pub(super) fn rit_a_synced_file_is_seen_and_its_old_hits_are_gone() {
    let mut nodes = file_with("src/a.ts", &strings(&["alphaOld"]));
    nodes.extend(file_with("src/b.ts", &strings(&["alphaKept"])));
    let mut index = SearchIndex::new("rank-sync", &nodes, true);
    assert_eq!(index.names("alpha", 10, 0), ["alphaOld", "alphaKept"]);
    index.replace_file("src/a.ts", &file_with("src/a.ts", &strings(&["alphaNew"])));
    let mut found = index.names("alpha", 10, 0);
    found.sort();
    assert_eq!(found, ["alphaKept", "alphaNew"]);
    assert!(index.names("alphaold", 10, 0).is_empty());
}

pub(super) fn rit_equal_scores_keep_row_order() {
    let files = ["z.ts", "m.ts", "a.ts"];
    let nodes: Vec<Node> = files
        .iter()
        .flat_map(|f| {
            file_with(&format!("src/{f}"), &strings(&["handle"]))
                .into_iter()
                .skip(1)
        })
        .collect();
    let mut index = SearchIndex::new("rank-ties", &nodes, true);
    let paths: Vec<String> = index
        .search("handle", &SearchOptions::default())
        .into_iter()
        .map(|r| r.node.file_path)
        .collect();
    assert_eq!(paths, ["src/z.ts", "src/m.ts", "src/a.ts"]);
}
