// codechi:test zit
use std::sync::Arc;
use std::time::Duration;

use super::build_ask::BuildAsk;
use super::client_shared::ClientShared;
use super::ensure_with::ensure_with;
use super::BuilderClientOptions;
use ::builder::EnsureOutcome;

mod integration {
    use super::*;

    #[test]
    fn a_builder_that_is_down_answers_none_and_records_nothing() {
        let lines = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = lines.clone();
        let mut options = BuilderClientOptions::new("/nonexistent");
        options.timings.up_wait = Duration::from_millis(1);
        options.log = Arc::new(move |line: &str| sink.lock().unwrap().push(line.to_string()));
        let shared = ClientShared::new(options);
        let ask = BuildAsk { open: false, project_path: "/x/r".into(), anchor_root: Some("/x".into()), folder: Some("cg-alt".into()) };
        assert_eq!(ensure_with(&shared, ask), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
        assert!(shared.lock().held.is_empty() && shared.lock().building.is_empty());
        assert_eq!(*lines.lock().unwrap(), vec!["ensure of /x/r failed: the index builder is not running".to_string()]);
    }
}
