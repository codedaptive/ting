mod support;

use repo_state_freshness::*;
use shared::test_support::TempDir;
use source_files::scan_directory;
use shared_model::ScanConfig;
use source_hash::MPEG_TS_SNIFF_BYTES;
use std::fs;
use std::path::{Path, PathBuf};
use store_handle::Store;
use graph_data::StoreBatch;
use support::tracked;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
const REMOVED: PendingChangeCounts = PendingChangeCounts {
    added: 0,
    modified: 0,
    removed: 1,
};

fn indexed(tmp: &TempDir, paths: &[&str]) -> (PathBuf, Store) {
    let root = tmp.join("project");
    let db = Store::open_writer(&tmp.join("index.db")).unwrap();
    let files: Vec<_> = paths.iter().map(|path| tracked(path)).collect();
    for file in &files {
        let path = root.join(&file.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "fn a() {}\n").unwrap();
    }
    db.write_batch(&StoreBatch {
        files: &files,
        ..Default::default()
    })
    .unwrap();
    (root, db)
}

fn check_both(root: &Path, store: &Store, scan: ScanConfig) {
    let options = ChangesSinceIndexOptions {
        scan,
        ..Default::default()
    };
    assert_eq!(changes_since_index(root, store.path(), &options).unwrap(), Some(REMOVED));
    assert_eq!(
        count_changes_since_index(&source_files::DiskSource, root, store, &options.scan).unwrap(),
        REMOVED
    );
    end_freshness_measurements();
}

#[cfg(unix)]
#[test]
fn rit_discovery_settings_decide_what_is_removed_and_an_unreadable_file_is_not_counted() {
    use std::os::unix::fs::PermissionsExt;

    struct RestoreRead(PathBuf, fs::Permissions);
    impl Drop for RestoreRead {
        fn drop(&mut self) {
            fs::set_permissions(&self.0, self.1.clone()).unwrap();
        }
    }

    let _guard = SERIAL.lock().unwrap();
    let tmp = TempDir::new("changes-since-index-scope");
    let (root, db) = indexed(&tmp, &["a.rs", "b.rs", "c.rs", "keep/d.rs"]);
    let path = root.join("b.rs");
    fs::write(&path, "pub fn changed_b() {}\n").unwrap();
    let _restore = RestoreRead(path.clone(), fs::metadata(&path).unwrap().permissions());
    fs::set_permissions(&path, fs::Permissions::from_mode(0)).unwrap();
    let scan = ScanConfig {
        exclude: vec!["keep/".into()],
        ..Default::default()
    };
    assert!(scan_directory(&root, &scan).iter().any(|p| p == "b.rs"));
    assert!(
        source_files_limits::read_bounded_source(&path).is_err(),
        "fixture must really be unreadable"
    );
    check_both(&root, &db, scan);
}

#[cfg(any(debug_assertions, feature = "test-support"))]
#[test]
fn rit_discovered_file_gone_before_read_is_removed_on_the_first_count() {
    use measurement_test_support::{changes_since_index_with_phases, MeasurementPhase};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let _guard = SERIAL.lock().unwrap();
    let tmp = TempDir::new("changes-since-index-race");
    let (root, db) = indexed(&tmp, &["a.rs", "b.rs", "c.rs", "d.rs", "z.rs"]);
    let removed = Arc::new(AtomicBool::new(false));
    let flag = removed.clone();
    let path = root.join("z.rs");
    let hook = Arc::new(move |phase, _: &measurement_test_support::MeasurementStop| {
        if phase == MeasurementPhase::Candidate("z.rs".into()) {
            fs::remove_file(&path).unwrap();
            flag.store(true, Ordering::SeqCst);
        }
    });
    let options = ChangesSinceIndexOptions::default();
    let first = changes_since_index_with_phases(&root, db.path(), &options, hook).unwrap();
    assert!(
        removed.load(Ordering::SeqCst),
        "z.rs was deleted between discovery and read"
    );
    assert_eq!(first, Some(REMOVED));
    assert_eq!(changes_since_index(&root, db.path(), &options).unwrap(), Some(REMOVED));
    end_freshness_measurements();
}

#[test]
fn rit_a_discovered_transport_stream_is_removed_when_tracked_and_absent_otherwise() {
    let _guard = SERIAL.lock().unwrap();
    let tmp = TempDir::new("classify-discovered-video");
    let (root, db) = indexed(&tmp, &["clip.ts"]);
    let mut bytes = vec![0; MPEG_TS_SNIFF_BYTES];
    for packet in bytes.chunks_mut(188) {
        packet[0] = 0x47;
    }
    let scan = ScanConfig::default();
    for name in ["clip.ts", "new.ts"] {
        fs::write(root.join(name), &bytes).unwrap();
        assert!(scan_directory(&root, &scan).iter().any(|path| path == name));
    }
    check_both(&root, &db, scan);
}
