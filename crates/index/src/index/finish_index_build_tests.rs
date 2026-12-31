// codechi:test rit
use super::finish_index_build::finish_index_build;
use super::index_test_support::{empty_result, store_in};
use crate::{
    GitIndexSnapshot, FRAMEWORKS_AT_INDEX_KEY, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY,
    INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY, INDEX_STATE_KEY, NOT_INDEXED_IGNORED_DATA_KEY,
    NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_DATA_KEY, NOT_INDEXED_PASSED_OVER_KEY, SCOPE_DIGEST_KEY,
};
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{Revision, Vcs};
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
use ::store::{IndexCompletion, Store};

mod integration {
    use super::*;

    #[test]
    fn finish_index_build_writes_every_closing_pair_in_one_finish() {
        const NO_MODULE_CONFIG: &str = r#"{"Cargo.toml":"absent","build/compile_commands.json":"absent","cmake-build-debug/compile_commands.json":"absent","cmake-build-release/compile_commands.json":"absent","compile_commands.json":"absent","go.mod":"absent","jsconfig.json":"absent","out/compile_commands.json":"absent","tsconfig.base.json":"absent","tsconfig.json":"absent"}"#;
        let git = FakeVcs {
            revision: Box::new(|_| Ok(Revision("head1".into()))),
            dirty_paths: Box::new(|_| Ok(vec!["z.rs".into()])),
            ..FakeVcs::default()
        };
        let snapshot = GitIndexSnapshot { head: "head1".into(), stamp: "old".into(), dirty: Some(vec!["a.rs".into()]), clear: false };
        let vcs: &dyn Vcs = &git;
        let dirty = r#"{"commit":"head1","paths":["a.rs","z.rs"]}"#;
        let not_indexed = [
            (NOT_INDEXED_PASSED_OVER_KEY, "7".to_string()),
            (NOT_INDEXED_PASSED_OVER_DATA_KEY, "2".to_string()),
            (NOT_INDEXED_IGNORED_DATA_KEY, "4".to_string()),
        ];
        let mut result = empty_result();
        (result.success, result.files_discovered, result.files_indexed) = (true, 1, 1);
        type Finished = (IndexCompletion, u64, Option<&'static str>);
        let finished: Finished = (IndexCompletion::Complete, 1, None);
        let left_open: Finished = (IndexCompletion::Incomplete, 0, Some("9"));
        #[rustfmt::skip]
        let rows: [(&str, bool, Option<(&dyn Vcs, &GitIndexSnapshot)>, Option<&str>, Option<&str>, Option<&str>, Finished); 3] = [
            ("with git and a digest: the git state as a full write, the digest recorded",
                false, Some((vcs, &snapshot)), Some("digest1"), Some("head1"), Some(dirty), finished),
            ("without git or a digest: no git state, no digest", false, None, None, None, None, finished),
            ("a step of its caller's job: the pairs land, the mark, the count and the retired count stay",
                true, Some((vcs, &snapshot)), Some("digest1"), Some("head1"), Some(dirty), left_open),
        ];
        for (i, (row, job_step, git, digest, commit, dirty, expected)) in rows.into_iter().enumerate() {
            let (dir, store) = store_in(&format!("finish-index-build-{i}"));
            store.set_metadata(NOT_INDEXED_IGNORED_PATHS_KEY, "9", 1).unwrap();
            store.begin_index_job(1).unwrap();
            let content = store.content_revision().unwrap();
            finish_index_build(
                &store, &dir.join("project"), git, digest, &[], &["vapor".into()], &[], false, &result, &not_indexed,
                9, job_step, false,
            )
            .unwrap();
            let retired = store.metadata(NOT_INDEXED_IGNORED_PATHS_KEY).unwrap();
            let left = (store.own_completion().unwrap(), store.write_count().unwrap(), retired.as_deref());
            assert_eq!(left, expected, "{row}: the mark, the write count and the retired count");
            assert_eq!(store.content_revision().unwrap(), content, "{row}: the finish writes no content rows");
            let read = |key| store.metadata(key).unwrap();
            assert_eq!(read(MODULE_CONFIG_METADATA_KEY).as_deref(), Some(NO_MODULE_CONFIG), "{row}");
            assert_eq!(read(FRAMEWORKS_AT_INDEX_KEY).as_deref(), Some(r#"["vapor"]"#), "{row}");
            assert_eq!((read(INDEXED_AT_COMMIT_KEY).as_deref(), read(INDEXED_DIRTY_PATHS_KEY).as_deref()), (commit, dirty));
            assert_eq!(read(INDEXED_WITH_VERSION_KEY).as_deref(), Some(env!("CARGO_PKG_VERSION")), "{row}");
            assert_eq!(read(INDEXED_WITH_EXTRACTION_VERSION_KEY).as_deref(), Some("28"), "{row}");
            assert_eq!(read(INDEX_STATE_KEY).as_deref(), Some("complete"), "{row}");
            assert_eq!(read(SCOPE_DIGEST_KEY).as_deref(), digest, "{row}");
            let counts = (read(NOT_INDEXED_PASSED_OVER_KEY), read(NOT_INDEXED_PASSED_OVER_DATA_KEY), read(NOT_INDEXED_IGNORED_DATA_KEY));
            assert_eq!(counts, (Some("7".into()), Some("2".into()), Some("4".into())), "{row}: the not-indexed pairs land in the finish");
        }

        let (dir, writer) = store_in("finish-index-build-refused");
        let path = writer.path().to_path_buf();
        drop(writer);
        let reader = Store::open_reader(&path).unwrap();
        let refused = finish_index_build(
            &reader, &dir.join("project"), None, None, &[], &[], &[], false, &result, &not_indexed, 9, false, false,
        );
        assert!(refused.is_err(), "a reader cannot finish: {refused:?}");
        assert_eq!(reader.metadata(INDEX_STATE_KEY).unwrap(), None, "a refused finish writes none of the pairs");
    }
}
