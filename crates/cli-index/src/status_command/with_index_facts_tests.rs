// codechi:test rit
use super::render_status_text_tests::facts;
use super::with_index_facts::with_index_facts;
use ::index::{FrameworkChanges, IndexState, IndexStatusFacts};
use ::shared::IndexHealth;

#[test]
fn zut_copies_index_facts_and_preserves_all_other_status_fields() {
    let original = facts();
    let mut expected = original.clone();
    expected.index_state = Some(IndexState::Partial);
    expected.built_with_version = Some("1.6.2".into());
    expected.built_with_extraction_version = Some(27);
    expected.reindex_recommended = true;
    expected.frameworks_changed = Some(FrameworkChanges { added: vec!["react".into()], removed: vec!["vue".into()] });
    expected.health = IndexHealth { needs_reindex: vec!["a.rs".into()], parse_errors: vec!["b.rs".into()] };
    let index = IndexStatusFacts {
        state: Some(IndexState::Partial),
        built_with_version: Some("1.6.2".into()),
        built_with_extraction_version: Some(27),
        stale: false,
        reindex_recommended: true,
        frameworks_changed: Some(FrameworkChanges { added: vec!["react".into()], removed: vec!["vue".into()] }),
        health: IndexHealth { needs_reindex: vec!["a.rs".into()], parse_errors: vec!["b.rs".into()] },
    };
    assert_eq!(with_index_facts(original, index), expected);
}

#[test]
fn zut_absent_index_facts_replace_existing_facts_and_stale_is_not_carried() {
    let mut original = facts();
    original.index_state = Some(IndexState::Failed);
    original.built_with_version = Some("old".into());
    original.built_with_extraction_version = Some(3);
    original.reindex_recommended = true;
    original.frameworks_changed = Some(FrameworkChanges { added: vec!["old".into()], removed: vec![] });
    original.health = IndexHealth { needs_reindex: vec!["old".into()], parse_errors: vec!["old".into()] };
    let mut expected = facts();
    expected.index_state = None;
    let index = IndexStatusFacts {
        state: None, built_with_version: None, built_with_extraction_version: None,
        stale: true, reindex_recommended: false, frameworks_changed: None, health: IndexHealth::default(),
    };
    assert_eq!(with_index_facts(original, index), expected);
}
