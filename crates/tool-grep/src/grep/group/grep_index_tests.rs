// codechi:test rit
use super::grep_index::grep_index;
use ::source_files::hash_content;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::text_search::GrepError;
use ::tool_support::text_search::GrepOptions;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;

fn incoming(source: &str, target: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

#[test]
fn zit_grep_index_ranks_groups_stably_then_assigns_ids_and_counts_kept_hits() {
    let files = [
        ("a.ts", "needle a1\nneedle a2\nneedle a3\n"),
        ("b.ts", "needle b\n"),
        ("c.ts", "needle c\n"),
    ];
    let records: Vec<_> = files
        .iter()
        .map(|(path, body)| {
            let mut row = file_record(path, Language::Typescript, 1);
            row.size = body.len().try_into().unwrap();
            row.content_hash = hash_content(body);
            row
        })
        .collect();
    let mut nodes = Vec::new();
    for (id, path, line, name) in [
        ("a1", "a.ts", 1, "same"),
        ("a2", "a.ts", 2, "same"),
        ("a3", "a.ts", 3, "same"),
        ("b", "b.ts", 1, "bee"),
        ("c", "c.ts", 1, "see"),
    ] {
        let mut n = node(id, NodeKind::Function, path, Language::Typescript);
        n.start_line = line;
        n.end_line = line;
        n.end_column = 100;
        n.name = name.into();
        n.qualified_name = name.into();
        nodes.push(n);
    }
    let edges = [
        incoming("x1", "a3"),
        incoming("x2", "a3"),
        incoming("x3", "a1"),
        incoming("x4", "a2"),
        incoming("x5", "b"),
    ];
    let p = TestProject::with_rows("grep-index-order", &nodes, &edges, &records, false);
    for (path, body) in files {
        std::fs::write(p.root().join(path), body).unwrap();
    }
    let project = p.open();
    let opts = GrepOptions::default();
    let result = grep_index(&project, "needle", &opts).unwrap();
    assert_eq!(result.total_hits, 5);
    assert!(!result.strict);
    assert_eq!(
        result
            .groups
            .iter()
            .map(|g| (g.path.as_str(), g.in_degree, g.hits[0].line))
            .collect::<Vec<_>>(),
        [
            ("a.ts", 2, 3),
            ("a.ts", 1, 1),
            ("a.ts", 1, 2),
            ("b.ts", 1, 1),
            ("c.ts", 0, 1)
        ]
    );
    assert_eq!(
        result.groups[..3]
            .iter()
            .map(|g| g.symbol.as_ref().unwrap().id.as_str())
            .collect::<Vec<_>>(),
        ["a.ts#same", "a.ts#same~2", "a.ts#same~3"]
    );
    let saved = result.saved.unwrap();
    assert_eq!(saved.files, 3);
    assert_eq!(
        saved.baseline_chars,
        files
            .iter()
            .map(|(_, body)| u64::try_from(body.len()).unwrap())
            .sum::<u64>()
    );
    let capped = grep_index(
        &project,
        "needle",
        &GrepOptions {
            max_hits: 4,
            strict: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(capped.total_hits, 4);
    assert_eq!(capped.truncated.hits, 1);
    assert!(capped.strict);
    assert_eq!(capped.saved.unwrap().files, 2);
    let empty = grep_index(&project, "absent", &opts).unwrap();
    assert_eq!(empty.total_hits, 0);
    assert!(empty.saved.is_none());
    assert!(!empty.strict);
}

#[test]
fn grep_index_returns_v8_pattern_error_before_search() {
    let p = TestProject::new("grep-index-invalid", &[], false);
    let error = grep_index(&p.open(), "(", &GrepOptions::default()).unwrap_err();
    assert_eq!(
        error,
        GrepError::Pattern("Invalid regular expression: /(/: Unterminated group".into())
    );
}
