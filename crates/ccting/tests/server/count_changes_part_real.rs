// codechi:test zit
#![cfg(unix)]

use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::{index_settled, PendingChangeCounts, SCOPE_DIGEST_KEY};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::server_host::changes::count_changes_part;
use ::shared::git::default_vcs;
use ::shared::test_repo::{init_repo, TempDir};
use ::source_files::ScanConfig;
use ::store::location::database_path;
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::Store;
use std::path::Path;

struct Watch {
    quiet: bool,
    paths: Option<Vec<String>>,
}

impl FreshSync for Watch {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        Ok(0)
    }

    fn nothing_pending(&self, _: &Path) -> bool {
        self.quiet
    }

    fn pending_files(&self, _: &Path) -> Option<Vec<String>> {
        self.paths.clone()
    }
}

#[test]
fn quiet_watch_skips_only_for_a_settled_git_index() {
    let dir = TempDir::new("status-quiet-watch");
    let root = init_repo(&dir.path);
    let store = Store::open_writer(&database_path(&root)).unwrap();
    let vcs = default_vcs();
    let scan = ScanConfig::default();
    let options = IndexOptions {
        threads: 1,
        git: Some(&vcs),
        scan: Some(scan.clone()),
        ..Default::default()
    };
    assert!(index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
        .unwrap()
        .success);
    let recorded = store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
    let quiet = Watch { quiet: true, paths: Some(vec![]) };
    let counted = PendingChangeCounts { modified: 1, ..Default::default() };
    let run = || {
        let mut call = None;
        let counts = count_changes_part(
            Some(&quiet),
            &root,
            &vcs,
            &root,
            Some(&recorded),
            || index_settled(&store, &vcs, &root, &scan),
            || true,
            |watched| {
                call = Some(watched.map(<[String]>::to_vec));
                Ok(::repo_state::PendingChangeReport { counts: counted, sparse_unread: false })
            },
        )
        .unwrap();
        (call, counts.counts)
    };

    assert_eq!(run(), (None, PendingChangeCounts::default()), "settled");
    store.begin_index_job(1).unwrap();
    assert_eq!(run(), (Some(None), counted), "incomplete");
    store.finish_index_job(&Default::default(), &[], 2).unwrap();
    store.set_metadata(SCOPE_DIGEST_KEY, "changed", 3).unwrap();
    assert_eq!(run(), (Some(None), counted), "changed scope");
}
