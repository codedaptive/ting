// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;

use super::builder_freshness::BuilderFreshness;
use super::builder_test_support::{caught_up_or_hang, indexed_repo, service_with};
use super::hold_root::hold_root;
use ::watch_sync::WatchSyncOptions;
use ::watcher::{WatchOptions, WatchProbe};

mod integration {
    use super::*;

    #[test]
    fn a_held_root_has_a_state_by_any_spelling_and_one_not_held_none() {
        let root = indexed_repo("service-freshness-repo");
        let (service, _recorded) = service_with("service-freshness", |options| {
            options.watch_options = Arc::new(|| {
                let env = HashMap::from([("CCTING_NO_WATCH".to_string(), "1".to_string())]);
                let probe = WatchProbe { env: Some(env), is_wsl: Some(false) };
                WatchSyncOptions { watch: WatchOptions { probe, ..WatchOptions::default() }, ..WatchSyncOptions::default() }
            });
        });
        assert_eq!(service.freshness(&root), None);
        hold_root(&service.shared, &root, None);
        caught_up_or_hang(&service.shared, &root.to_string_lossy());
        // Watching is off by policy, so no OS file event can change the state; this checks the lookup by spelling.
        let expected = BuilderFreshness {
            root: root.to_string_lossy().into_owned(),
            watching: false,
            degraded_reason: None,
            recovering: false,
            pending_files: vec![],
        };
        assert_eq!(service.freshness(&root.join("src").join("..")), Some(expected));
    }
}
