// codechi:test zut
use super::render_status_text_tests::facts;
use super::with_build_facts::with_build_facts as apply_build_facts;
use index::{IndexBuildFacts, IndexState};

#[test]
fn with_build_facts() {
    for (state, version, extraction, stale, time) in [
        (Some(IndexState::Partial), Some("1.6.2"), Some(27), true, Some(1234)),
        (None, None, None, false, None),
    ] {
        let mut original = facts();
        original.index_state = Some(IndexState::Failed);
        original.built_with_version = Some("old".into());
        original.built_with_extraction_version = Some(3);
        original.reindex_recommended = !stale;
        original.last_indexed_ms = Some(5);
        let mut expected = original.clone();
        expected.index_state = state.clone();
        expected.built_with_version = version.map(str::to_owned);
        expected.built_with_extraction_version = extraction;
        expected.reindex_recommended = stale;
        expected.last_indexed_ms = time;
        let build = IndexBuildFacts { state, built_with_version: version.map(str::to_owned), built_with_extraction_version: extraction, stale };
        assert_eq!(apply_build_facts(original, build, time), expected);
    }
}
