use repo_state_freshness::*;
use shared::{test_support::TempDir, FileRecord, Language};
use source_files::hash_content;
use std::fs;
use store::{Store, StoreBatch};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn tracked(path: &str) -> FileRecord {
    let text = "fn a() {}\n";
    FileRecord {
        path: path.into(),
        content_hash: hash_content(text),
        size: text.len() as u64,
        language: Language::Rust,
        modified_at: 0,
        indexed_at: 1,
        node_count: 1,
        errors: None,
        generated: Some(false),
    }
}

#[test]
fn inline_and_bounded_counts_follow_content_and_scope_without_updating_the_index() {
    let _guard = SERIAL.lock().unwrap();
    let tmp = TempDir::new("status-count");
    let root = tmp.join("project");
    fs::create_dir_all(root.join("excluded")).unwrap();
    let db = Store::open_writer(&tmp.join("index.db")).unwrap();
    let files = ["a.rs", "gone.rs", "excluded/b.rs", "same.rs"].map(tracked);
    db.write_batch(&StoreBatch {
        files: &files,
        ..Default::default()
    })
    .unwrap();
    let revision = db.revision().unwrap();
    let hashes = db.file_hashes().unwrap();
    for file in &files {
        fs::write(root.join(&file.path), "fn a() {}\n").unwrap();
    }
    let mut options = ChangesSinceIndexOptions::default();
    assert_eq!(
        changes_since_index(&root, &db, &options).unwrap(),
        Some(PendingChangeCounts::default())
    );
    let path = root.join("a.rs");
    let time = fs::metadata(&path).unwrap().modified().unwrap();
    fs::write(&path, "fn b() {}\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(time)
        .unwrap();
    fs::remove_file(root.join("gone.rs")).unwrap();
    fs::write(root.join("new.rs"), "fn new() {}").unwrap();
    options.scan.exclude.push("excluded/".into());
    let expected = PendingChangeCounts {
        added: 1,
        modified: 1,
        removed: 2,
    };
    assert_eq!(count_changes_since_index(&root, &db, &options.scan).unwrap(), expected);
    assert_eq!(changes_since_index(&root, &db, &options).unwrap(), Some(expected));
    end_freshness_measurements();
    assert_eq!(db.revision().unwrap(), revision);
    assert_eq!(db.file_hashes().unwrap(), hashes);
}

#[cfg(unix)]
#[test]
fn inline_reads_the_open_connection_while_the_worker_reports_a_missing_index() {
    let _guard = SERIAL.lock().unwrap();
    let tmp = TempDir::new("reader");
    let root = tmp.join("project");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("new.rs"), "fn new() {}").unwrap();
    let path = tmp.join("index.db");
    let writer = Store::open_writer(&path).unwrap();
    let reader = Store::open_reader(&path).unwrap();
    drop(writer);
    fs::remove_file(&path).unwrap();
    assert_eq!(
        count_changes_since_index(&root, &reader, &source_files::ScanConfig::default())
            .unwrap()
            .added,
        1
    );
    let error = changes_since_index(&root, &reader, &ChangesSinceIndexOptions::default()).unwrap_err();
    assert!(matches!(error, store::StoreError::NoIndex {path: p} if p == path));
    assert!(!path.exists());
}
