use super::*;

#[test]
fn edge_order_is_score_file_line_then_id_with_missing_line_last() {
    let facts = Facts {
        imports: vec!["B".into()],
        ..Facts::default()
    };
    let mut rows = Vec::new();
    for (id, file, line, confidence) in [
        ("z", "z.swift", Some(1), 0.7),
        ("n", "a.swift", None, 1.0),
        ("b", "a.swift", Some(2), 1.0),
        ("a", "a.swift", Some(2), 1.0),
        ("x", "b.swift", Some(1), 1.0),
    ] {
        let mut r = row();
        r.caller_id = id.into();
        r.caller_file = file.into();
        r.line = line;
        r.confidence = confidence;
        rows.push(r);
    }
    let s = rank_suspects(rows, &facts, &SuspectOptions::default());
    assert_eq!(
        s[0].edges.iter().map(|e| e.caller_id.as_str()).collect::<Vec<_>>(),
        ["z", "a", "b", "n", "x"]
    );
}

#[test]
fn target_order_uses_count_utf16_name_id_and_limit() {
    let mut rows = Vec::new();
    for (id, name) in [
        ("z", "\u{FF61}"),
        ("b", "\u{1F600}"),
        ("a", "\u{1F600}"),
        ("count", "z"),
    ] {
        let mut r = row();
        r.target_id = id.into();
        r.target_qualified_name = name.into();
        rows.push(r);
    }
    let mut extra = row();
    extra.target_id = "count".into();
    extra.target_qualified_name = "z".into();
    rows.push(extra);
    let mut high = row();
    high.target_id = "high".into();
    high.confidence = 0.5;
    rows.push(high);
    let options = SuspectOptions {
        limit: Some(4),
        max_edges_per_target: 5,
    };
    let s = rank_suspects(rows, &Facts::default(), &options);
    assert_eq!(
        s.iter().map(|v| v.target_id.as_str()).collect::<Vec<_>>(),
        ["high", "count", "a", "b"]
    );
}

#[test]
fn identical_edge_sort_keys_preserve_input_order() {
    let mut a = row();
    a.caller_name = "first".into();
    let mut b = row();
    b.caller_name = "second".into();
    let s = rank_suspects([a, b], &Facts::default(), &SuspectOptions::default());
    assert_eq!(
        s[0].edges.iter().map(|e| e.caller_name.as_str()).collect::<Vec<_>>(),
        ["first", "second"]
    );
}
