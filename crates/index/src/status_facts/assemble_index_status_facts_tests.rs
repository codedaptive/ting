// codechi:test zut
use super::{assemble_index_status_facts, FrameworkChanges, IndexState, StatusFactsInputs};
use shared::IndexHealth;

fn empty_inputs() -> StatusFactsInputs<'static> {
    StatusFactsInputs {
        index_state: None,
        indexed_with_version: None,
        indexed_with_extraction_version: None,
        frameworks_since_index: None,
        resolver_frameworks_at_index: None,
        last_indexed_at: None,
        health: IndexHealth::default(),
    }
}

#[test]
fn zut_empty_store_has_no_facts_or_reindex_recommendation() {
    let facts = assemble_index_status_facts(empty_inputs(), 28, || panic!("not detected"));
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
    let mut inputs = empty_inputs();
    inputs.indexed_with_version = Some(" 1.2.3-custom ");
    inputs.indexed_with_extraction_version = Some("28");
    let facts = assemble_index_status_facts(inputs, 28, || panic!("not detected"));
    assert_eq!(facts.built_with_version.as_deref(), Some(" 1.2.3-custom "));
    assert_eq!(facts.built_with_extraction_version, Some(28));
}

#[test]
fn zut_stale_index_recommends_reindex_without_framework_changes() {
    let mut inputs = empty_inputs();
    inputs.last_indexed_at = Some(1);
    inputs.indexed_with_extraction_version = Some("27");
    let facts = assemble_index_status_facts(inputs, 28, || panic!("not detected"));
    assert!(facts.stale);
    assert_eq!(facts.frameworks_changed, None);
    assert!(facts.reindex_recommended);
}

#[test]
fn zut_framework_change_recommends_reindex_when_stamp_is_current() {
    let mut inputs = empty_inputs();
    inputs.last_indexed_at = Some(1);
    inputs.indexed_with_extraction_version = Some("28");
    inputs.resolver_frameworks_at_index = Some(r#"["vue"]"#);
    let facts = assemble_index_status_facts(inputs, 28, || Some(vec!["react".into()]));
    assert!(!facts.stale);
    assert_eq!(facts.frameworks_changed, Some(FrameworkChanges {
        added: vec!["react".into()], removed: vec!["vue".into()],
    }));
    assert!(facts.reindex_recommended);
}

#[test]
fn zut_state_is_parsed() {
    let mut inputs = empty_inputs();
    inputs.index_state = Some("partial");
    let facts = assemble_index_status_facts(inputs, 28, || panic!("not detected"));
    assert_eq!(facts.state, Some(IndexState::Partial));
}

#[test]
fn zut_health_is_passed_through_unchanged() {
    let health = IndexHealth {
        needs_reindex: vec!["missing.rs".into()],
        parse_errors: vec!["broken.rs".into()],
    };
    let inputs = StatusFactsInputs { health: health.clone(), ..empty_inputs() };
    let facts = assemble_index_status_facts(inputs, 28, || panic!("not detected"));
    assert_eq!(facts.health, health);
}
