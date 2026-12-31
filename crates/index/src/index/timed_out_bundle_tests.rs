// codechi:test rit
mod integration {
    use std::collections::HashMap;
    use std::time::Duration;

    use ::repo_state::git::temp_dir;

    use super::super::index_test_support::{timeout_entry, write};
    use super::super::timed_out_bundle::timed_out_bundle;
    use super::super::FileOutcome;

    #[test]
    fn rit_a_timed_out_file_is_recorded_with_its_text_no_nodes_and_the_timeout() {
        let dir = temp_dir("timed-out-bundle");
        write(&dir, "src/t.rs", "pub fn t() {}\n");
        let bundle = timed_out_bundle(&dir, "src/t.rs", &HashMap::new(), 7, Duration::from_secs(30));
        assert_eq!(bundle.outcome, FileOutcome::Errored);
        assert!(bundle.record.is_some());
        assert!(bundle.nodes.is_empty());
        assert_eq!(bundle.errors, vec![timeout_entry("src/t.rs")]);
        assert_eq!(bundle.text.as_deref(), Some("pub fn t() {}\n"));
    }

    #[test]
    fn rit_a_timed_out_file_that_is_gone_is_a_read_error_with_no_record() {
        let dir = temp_dir("timed-out-bundle-gone");
        let bundle = timed_out_bundle(&dir, "src/gone.rs", &HashMap::new(), 7, Duration::from_secs(30));
        assert_eq!(bundle.outcome, FileOutcome::ReadError);
        assert!(bundle.record.is_none());
    }
}
