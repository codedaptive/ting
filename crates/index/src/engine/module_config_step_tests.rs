// codechi:test zit

use std::time::Instant;

use super::engine_test_support::{hand_store, put};
use super::module_config_step::module_config_step;
use super::sync_run::SyncRun;
use crate::IndexOptions;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;

mod integration {
    use super::*;

    #[test]
    fn stopped_config_change_is_left_for_the_next_sync() {
        let (dir, store) = hand_store("module-config-stop", &[], &[]);
        put(&dir, "tsconfig.json", "{}");
        store.set_metadata(MODULE_CONFIG_METADATA_KEY, r#"{"tsconfig.json":"absent"}"#, 1).unwrap();
        let options = IndexOptions { resolve: true, ..IndexOptions::default() };
        let stop = std::sync::atomic::AtomicBool::new(true);
        let run = SyncRun {
            root: &dir, store: &store, options: &options, indexed_at: 7,
            cancel: Some(&stop), started: Instant::now(),
        };
        let mut pending = false;
        let result = module_config_step(&run, &mut pending, &mut || panic!("unexpected write"));
        assert_eq!(result.unwrap(), (true, None));
        assert!(!pending);
    }

    #[test]
    fn module_config_step_reports_a_moved_config_and_records_its_snapshot_once_requeued() {
        const STORED: &str = r#"{"tsconfig.json":"absent"}"#;
        const TSCONFIG: &str = r#"{"compilerOptions":{"baseUrl":"."}}"#;
        #[rustfmt::skip]
        let rows: [(&str, bool, Option<&str>, Option<&str>, bool, bool); 5] = [
            ("a config that appeared since the stamp: changed, new snapshot recorded",
                true, Some(STORED), Some(TSCONFIG), true, true),
            ("no config moved but the snapshot has new keys: unchanged, snapshot kept",
                true, Some(STORED), None, false, false),
            ("no snapshot stored: nothing to compare, none written",
                true, None, Some(TSCONFIG), false, false),
            ("resolution off with a moved config: nothing",
                false, Some(STORED), Some(TSCONFIG), false, false),
            ("resolution off with no snapshot: nothing",
                false, None, Some(TSCONFIG), false, false),
        ];
        for (i, (name, resolve, stored, tsconfig, changed, synthesis)) in rows.into_iter().enumerate() {
            let (dir, store) = hand_store(&format!("module-config-step-{i}"), &[], &[]);
            let root = dir.join("project");
            std::fs::create_dir_all(&root).unwrap();
            if let Some(text) = tsconfig {
                put(&root, "tsconfig.json", text);
            }
            if let Some(snapshot) = stored {
                store.set_metadata(MODULE_CONFIG_METADATA_KEY, snapshot, 1).unwrap();
            }
            let options = IndexOptions { resolve, ..IndexOptions::default() };
            let run = SyncRun { root: &root, store: &store, options: &options, indexed_at: 7, cancel: None, started: Instant::now() };
            let (mut pending, mut marks) = (false, 0);
            let returned = module_config_step(&run, &mut pending, &mut || {
                marks += 1;
                Ok(())
            });
            let (moved, snapshot) = returned.unwrap();
            assert_eq!(moved, changed, "{name}");
            assert_eq!(snapshot.is_some(), resolve, "{name}: the step's snapshot goes to the finish");
            assert_eq!(marks, usize::from(changed), "{name}: the mark is asked for before a reopen write only");
            assert_eq!(store.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref() == Some("1"), synthesis, "{name}");
            let recorded = if changed { snapshot.as_deref() } else { stored };
            assert_eq!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().as_deref(), recorded, "{name}: recorded snapshot");
            if changed {
                assert_ne!(recorded, stored, "{name}: the recorded snapshot is the new one");
            }
        }
    }
}
