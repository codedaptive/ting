// codechi:test rit
use super::context_retrieval_fixture::context_retrieval_fixture;
use super::*;
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_text_channel_honors_copybook_term_exclusion() {
    let d = context_retrieval_fixture("ctx-text-channel");
    let p = d.open();
    let hits = context_text_matches(
        &p,
        "AlphaService",
        &std::collections::HashSet::from(["ALPHASERVICE".into(), "ALPHA".into(), "SERVICE".into()]),
        &Default::default(),
    )
    .unwrap();
    assert!(hits.is_empty());
}

#[test]
fn rit_text_search_reports_a_reader_failure_even_when_like_would_match() {
    use ::shared::Language;
    use ::shared::NodeKind;
    use ::store::location::database_path;
    use ::tool_support::project::test_project::node;
    use ::tool_support::project::test_project::TestProject;
    use ::search::search::corpus::SearchWriter;

    let dir = TestProject::with_rows(
        "ctx-text-reader-error",
        &[node(
            "AlphaService",
            NodeKind::Class,
            "src/a.rs",
            Language::Rust,
        )],
        &[],
        &[],
        true,
    );
    let project = dir.open();
    let db = database_path(dir.root());
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.discard(&db).unwrap();
    assert!(context_text_matches(
        &project,
        "AlphaService",
        &Default::default(),
        &Default::default(),
    )
    .is_err());
}

/// One ordinary definition and three nodes sharing its name prefix: two imports and a parameter.
fn noisy_project(label: &str) -> TestProject {
    let nodes = [
        node(
            "AlphaService",
            NodeKind::Class,
            "src/alpha/service.rs",
            Language::Rust,
        ),
        node(
            "AlphaServiceAdapter",
            NodeKind::Import,
            "src/alpha/adapter.rs",
            Language::Rust,
        ),
        node(
            "AlphaServiceClient",
            NodeKind::Import,
            "src/alpha/client.rs",
            Language::Rust,
        ),
        node(
            "AlphaServiceConfig",
            NodeKind::Parameter,
            "src/alpha/service.rs",
            Language::Rust,
        ),
    ];
    TestProject::with_rows(label, &nodes, &[], &[], true)
}

/// One file node: a kind the high-value defaults leave out and the fallback list admits.
fn file_only_project(label: &str) -> TestProject {
    let nodes = [node(
        "AlphaServiceFile",
        NodeKind::File,
        "src/alpha/service.rs",
        Language::Rust,
    )];
    TestProject::with_rows(label, &nodes, &[], &[], true)
}

/// Options for a text search of "AlphaService" at search limit 1, so the text channel keeps at most two hits.
fn text_options(node_kinds: Option<Vec<NodeKind>>) -> FindRelevantContextOptions {
    FindRelevantContextOptions {
        search_limit: 1,
        node_kinds,
        ..Default::default()
    }
}

#[test]
fn rit_explicit_empty_kinds_keep_the_definition_and_drop_import_and_parameter_noise() {
    let d = noisy_project("ctx-text-empty-kinds");
    let p = d.open();
    let hits = context_text_matches(
        &p,
        "AlphaService",
        &Default::default(),
        &text_options(Some(Vec::new())),
    )
    .unwrap();
    let names: Vec<&str> = hits.iter().map(|r| r.node.name.as_str()).collect();
    assert!(
        names.contains(&"AlphaService"),
        "definition displaced: {names:?}"
    );
    assert!(
        hits.iter()
            .all(|r| !matches!(r.node.kind, NodeKind::Import | NodeKind::Parameter)),
        "noise included: {names:?}"
    );
}

#[test]
fn rit_explicit_empty_kinds_admit_the_fallback_only_file_kind() {
    let d = file_only_project("ctx-text-empty-file");
    let p = d.open();
    let hits = context_text_matches(
        &p,
        "AlphaService",
        &Default::default(),
        &text_options(Some(Vec::new())),
    )
    .unwrap();
    let names: Vec<&str> = hits.iter().map(|r| r.node.name.as_str()).collect();
    assert!(
        hits.iter().any(|r| r.node.kind == NodeKind::File),
        "file kind dropped: {names:?}"
    );
}

#[test]
fn rit_unset_kinds_keep_the_definition_and_drop_import_and_parameter_noise() {
    let d = noisy_project("ctx-text-unset-kinds");
    let p = d.open();
    let hits =
        context_text_matches(&p, "AlphaService", &Default::default(), &text_options(None)).unwrap();
    let names: Vec<&str> = hits.iter().map(|r| r.node.name.as_str()).collect();
    assert!(
        names.contains(&"AlphaService"),
        "definition displaced: {names:?}"
    );
    assert!(
        hits.iter()
            .all(|r| !matches!(r.node.kind, NodeKind::Import | NodeKind::Parameter)),
        "noise included: {names:?}"
    );
}

#[test]
fn rit_unset_kinds_leave_the_fallback_only_file_kind_out() {
    let d = file_only_project("ctx-text-unset-file");
    let p = d.open();
    let hits =
        context_text_matches(&p, "AlphaService", &Default::default(), &text_options(None)).unwrap();
    let names: Vec<&str> = hits.iter().map(|r| r.node.name.as_str()).collect();
    assert!(hits.is_empty(), "file kind admitted: {names:?}");
}

#[test]
fn rit_explicit_import_kind_admits_imports_and_drops_the_definition() {
    let d = noisy_project("ctx-text-import-kind");
    let p = d.open();
    let hits = context_text_matches(
        &p,
        "AlphaService",
        &Default::default(),
        &text_options(Some(vec![NodeKind::Import])),
    )
    .unwrap();
    let names: Vec<&str> = hits.iter().map(|r| r.node.name.as_str()).collect();
    assert!(
        hits.iter().any(|r| r.node.kind == NodeKind::Import),
        "imports dropped: {names:?}"
    );
    assert!(
        hits.iter().all(|r| r.node.kind == NodeKind::Import),
        "non-import admitted: {names:?}"
    );
}
