// codechi:test rit
//! Tests of `module_config_step`. Its reopening joins a whole sync, so those cases go through `sync_paths` in
//! crates/tessera/tests/sync/sync_module_config.rs; this one checks what the step leaves stored.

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
    fn module_config_step_reports_a_moved_config_and_leaves_the_stored_snapshot_to_the_finish() {
        const STORED: &str = r#"{"tsconfig.json":"absent"}"#;
        const TSCONFIG: &str = r#"{"compilerOptions":{"baseUrl":"."}}"#;
        // (row, resolve, stored snapshot, root tsconfig.json, returned changed and mark asked for, synthesis pending)
        #[rustfmt::skip]
        let rows: [(&str, bool, Option<&str>, Option<&str>, bool, bool); 5] = [
            ("a config that appeared since the stamp: changed, snapshot kept",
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
            assert_eq!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().as_deref(), stored, "{name}: snapshot untouched");
        }
    }
}
