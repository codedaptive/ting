use super::*;

#[test]
fn flags_union_score_max_and_edge_count_include_omitted_edges() {
    use SuspectFlag::*;
    let facts = Facts {
        std_method: true,
        definitions: 2,
        imports: vec!["B".into()],
        ..Facts::default()
    };
    let mut a = row();
    a.confidence = 0.7;
    let mut b = row();
    b.caller_file = "Sources/C/main.swift".into();
    b.confidence = 1.0;
    // Imports apply to both files, so make the target different on the second row instead.
    b.target_file = "Sources/D/file.swift".into();
    let result = rank_suspects(
        [a, b],
        &facts,
        &SuspectOptions {
            limit: None,
            max_edges_per_target: 1,
        },
    );
    let s = &result[0];
    assert_eq!(
        s.flags,
        vec![StdCollision, MissingImport, SeveralDefinitions, LowConfidence]
    );
    assert_eq!((s.score, s.edge_count, s.definitions), (9, 2, 2));
    assert_eq!(s.edges.len(), 1);
    assert_eq!(s.edges[0].flags, vec![StdCollision, MissingImport, SeveralDefinitions]);
}

#[test]
fn zero_edge_cap_still_counts_and_scores_every_row() {
    let mut a = row();
    a.confidence = 0.7;
    let mut b = row();
    b.confidence = 0.7;
    let s = rank_suspects(
        [a, b],
        &Facts::default(),
        &SuspectOptions {
            limit: None,
            max_edges_per_target: 0,
        },
    );
    assert_eq!((s[0].edge_count, s[0].score), (2, 4));
    assert!(s[0].edges.is_empty());
    assert_eq!(s[0].flags, vec![SuspectFlag::MissingImport, SuspectFlag::LowConfidence]);
}

#[test]
fn edge_cap_keeps_best_after_multiple_trims() {
    let mut rows = Vec::new();
    for line in [8, 7, 6, 5, 4, 3, 2, 1] {
        let mut r = row();
        r.line = Some(line);
        rows.push(r);
    }
    let s = rank_suspects(
        rows,
        &Facts::default(),
        &SuspectOptions {
            limit: None,
            max_edges_per_target: 2,
        },
    );
    assert_eq!(s[0].edge_count, 8);
    assert_eq!(
        s[0].edges.iter().map(|e| e.line).collect::<Vec<_>>(),
        [Some(1), Some(2)]
    );
}

#[test]
fn low_confidence_cutoff_is_strict() {
    let mut a = row();
    a.confidence = 0.8;
    let mut b = row();
    b.confidence = 0.79;
    let s = rank_suspects([a, b], &Facts::default(), &SuspectOptions::default());
    assert_eq!(
        s[0].edges[0].flags,
        vec![SuspectFlag::MissingImport, SuspectFlag::LowConfidence]
    );
    assert_eq!(s[0].edges[1].flags, vec![SuspectFlag::MissingImport]);
    let known = Facts {
        definitions: 1,
        imports: vec!["B".into()],
        ..Default::default()
    };
    let at_cutoff = CandidateRow {
        confidence: 0.8,
        ..row()
    };
    let clean = rank_suspects([at_cutoff], &known, &SuspectOptions::default());
    assert!(clean[0].flags.is_empty());
    assert_eq!(clean[0].score, 0);
}

#[test]
fn facts_are_cached_once_per_key() {
    let facts = Facts::default();
    let mut a = row();
    a.target_id = "a".into();
    let mut b = row();
    b.target_id = "b".into();
    let mut c = row();
    c.target_id = "c".into();
    c.target_name = "g".into();
    c.caller_file = "Sources/C/main.swift".into();
    let result = rank_suspects([a, b, c], &facts, &SuspectOptions::default());
    assert_eq!(result.len(), 3);
    let calls = facts.calls.borrow();
    assert_eq!(calls.get("cargo"), Some(&1));
    assert_eq!(calls.get("defs:swift:f"), Some(&1));
    assert_eq!(calls.get("defs:swift:g"), Some(&1));
    assert_eq!(calls.get("imports:Sources/A/main.swift"), Some(&1));
    assert_eq!(calls.get("imports:Sources/C/main.swift"), Some(&1));
}
