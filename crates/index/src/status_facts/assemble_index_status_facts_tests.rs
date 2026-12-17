// codechi:test rit
use super::{assemble_index_status_facts, FrameworkChanges, IndexState, StatusFactsInputs};
use shared::{FileRecord, IndexHealth, Language};

fn empty_inputs<'a>(files: &'a [FileRecord]) -> StatusFactsInputs<'a> {
    StatusFactsInputs {
        index_state: None,
        indexed_with_version: None,
        indexed_with_extraction_version: None,
        frameworks_since_index: None,
        resolver_frameworks_at_index: None,
        last_indexed_at: None,
        files,
    }
}

#[test]
fn zut_empty_store_has_no_facts_or_reindex_recommendation() {
    // fork index.ts:1097-1117, 2184-2215, 2992-3013; codegraph.ts:1253,1322
    let facts = assemble_index_status_facts(&empty_inputs(&[]), 28, || panic!("not detected"));
    assert_eq!(facts.state, None);
    assert_eq!(facts.built_with_version, None);
    assert_eq!(facts.built_with_extraction_version, None);
    assert!(!facts.stale);
    assert_eq!(facts.frameworks_changed, None);
    assert!(!facts.reindex_recommended);
    assert_eq!(facts.health, IndexHealth { needs_reindex: vec![], parse_errors: vec![] });
}

#[test]
fn zut_build_stamps_read_back() {
    // fork index.ts:2197-2202
    let mut inputs = empty_inputs(&[]);
    inputs.indexed_with_version = Some(" 1.2.3-custom ");
    inputs.indexed_with_extraction_version = Some("28");
    let facts = assemble_index_status_facts(&inputs, 28, || panic!("not detected"));
    assert_eq!(facts.built_with_version.as_deref(), Some(" 1.2.3-custom "));
    assert_eq!(facts.built_with_extraction_version, Some(28));
}

#[test]
fn zut_stale_index_recommends_reindex_without_framework_changes() {
    // fork index.ts:2211-2215; codegraph.ts:1253,1322
    let mut inputs = empty_inputs(&[]);
    inputs.last_indexed_at = Some(1);
    inputs.indexed_with_extraction_version = Some("27");
    let facts = assemble_index_status_facts(&inputs, 28, || panic!("not detected"));
    assert!(facts.stale);
    assert_eq!(facts.frameworks_changed, None);
    assert!(facts.reindex_recommended);
}

#[test]
fn zut_framework_change_recommends_reindex_when_stamp_is_current() {
    // fork index.ts:1097-1117, 2211-2215; codegraph.ts:1253,1322
    let mut inputs = empty_inputs(&[]);
    inputs.last_indexed_at = Some(1);
    inputs.indexed_with_extraction_version = Some("28");
    inputs.resolver_frameworks_at_index = Some(r#"["vue"]"#);
    let facts = assemble_index_status_facts(&inputs, 28, || vec!["react".into()]);
    assert!(!facts.stale);
    assert_eq!(facts.frameworks_changed, Some(FrameworkChanges {
        added: vec!["react".into()], removed: vec!["vue".into()],
    }));
    assert!(facts.reindex_recommended);
}

#[test]
fn zut_state_is_parsed() {
    // fork index.ts:2184-2189
    let mut inputs = empty_inputs(&[]);
    inputs.index_state = Some("partial");
    let facts = assemble_index_status_facts(&inputs, 28, || panic!("not detected"));
    assert_eq!(facts.state, Some(IndexState::Partial));
}

#[test]
fn zut_health_is_filled_from_files() {
    // fork index.ts:2992-3013, queries.ts:4426
    let files = [FileRecord {
        path: "missing.rs".into(), content_hash: "hash".into(), language: Language::Rust,
        size: 1, modified_at: 0, indexed_at: 1, node_count: 0, errors: None, test_level: None, generated: None,
    }];
    let facts = assemble_index_status_facts(&empty_inputs(&files), 28, || panic!("not detected"));
    assert_eq!(facts.health, IndexHealth { needs_reindex: vec!["missing.rs".into()], parse_errors: vec![] });
}
