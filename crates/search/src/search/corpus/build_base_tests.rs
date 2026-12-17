// codechi:test rit
use std::cell::Cell;
use std::io::Read;
use std::path::Path;

use super::build_base::{build_base, build_base_before_wal_check};
use super::corpus_test_support::{kit_document_count, kit_hits, sqlite_objects};
use ::shared::test_support::TempDir;

fn tokens(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_string).collect()
}

/// The files beside the base that a finished build must not leave: the build and its shard, with their WAL files.
fn leftovers(dir: &Path) -> Vec<String> {
    let mut names = Vec::new();
    for stem in [
        "ccting-search-base-1.db.tmp",
        "ccting-search-base-1.db.shard",
    ] {
        for suffix in ["", "-wal", "-shm"] {
            let name = format!("{stem}{suffix}");
            if dir.join(&name).exists() {
                names.push(name);
            }
        }
    }
    names
}

#[test]
fn rit_the_base_is_renamed_into_place_in_wal_mode_with_every_posting() {
    let dir = TempDir::new("build-base");
    let path = dir.join("ccting-search-base-1.db");
    let docs = [
        ("n1", "a.ts", tokens("get user")),
        ("n2", "b.ts", tokens("set user user")),
    ];
    build_base(&path, &docs, &mut || {}).unwrap();
    let mut header = [0u8; 20];
    std::fs::File::open(&path)
        .unwrap()
        .read_exact(&mut header)
        .unwrap();
    assert_eq!([header[18], header[19]], [2, 2], "WAL");
    assert!(!dir.join("ccting-search-base-1.db.tmp").exists());
    assert_eq!(kit_hits(&path, "user"), ["n1", "n2"]);
    assert_eq!(kit_hits(&path, "set"), ["n2"]);
}

#[test]
fn rit_the_base_holds_exactly_the_docs_with_no_padding() {
    let dir = TempDir::new("build-base-count");
    let path = dir.join("ccting-search-base-1.db");
    let docs = [
        ("n1", "a.ts", tokens("get user")),
        ("n2", "b.ts", tokens("set user user")),
        ("n3", "c.ts", tokens("name")),
    ];
    build_base(&path, &docs, &mut || {}).unwrap();
    assert_eq!(kit_document_count(&path), docs.len());
}

#[test]
fn rit_the_base_is_a_merged_kit_store_with_its_item_index_and_no_build_files_left() {
    let dir = TempDir::new("build-base-merged");
    let path = dir.join("ccting-search-base-1.db");
    build_base(&path, &[("n1", "a.ts", tokens("get user"))], &mut || {}).unwrap();
    assert!(
        sqlite_objects(&path, "index").contains(&"idx_iix_tf_item".to_string()),
        "{:?}",
        sqlite_objects(&path, "index")
    );
    assert_eq!(leftovers(&dir.path), Vec::<String>::new());
}

#[test]
fn rit_a_file_left_by_a_crashed_build_is_replaced() {
    let dir = TempDir::new("build-base-stale");
    let path = dir.join("ccting-search-base-1.db");
    std::fs::write(&path, b"stale").unwrap();
    std::fs::write(dir.join("ccting-search-base-1.db.tmp"), b"stale").unwrap();
    std::fs::write(dir.join("ccting-search-base-1.db.shard"), b"stale").unwrap();
    build_base(&path, &[("n1", "a.ts", tokens("x"))], &mut || {}).unwrap();
    assert_eq!(kit_hits(&path, "x"), ["n1"]);
    assert_eq!(kit_document_count(&path), 1);
    assert_eq!(leftovers(&dir.path), Vec::<String>::new());
}

#[test]
fn rit_nonempty_building_wal_rejects_the_build_and_cleans_up() {
    let dir = TempDir::new("build-base-wal-guard");
    let path = dir.join("ccting-search-base-1.db");
    let building = dir.join("ccting-search-base-1.db.tmp");
    let wal = dir.join("ccting-search-base-1.db.tmp-wal");
    let result = build_base_before_wal_check(&path, &[("n1", "a.ts", tokens("alpha"))], &|seen| {
        assert_eq!(seen, building);
        assert!(!dir.join("ccting-search-base-1.db.shard").exists());
        std::fs::write(&wal, b"frames").unwrap();
    });
    let error = result.unwrap_err();
    assert!(error.starts_with("search sidecar:"), "{error}");
    assert!(error.contains(wal.to_str().unwrap()), "{error}");
    assert_eq!(leftovers(&dir.path), Vec::<String>::new());
    assert!(!path.exists());
}

#[test]
fn rit_checkpointed_building_wal_is_empty_and_all_postings_reach_the_base() {
    let dir = TempDir::new("build-base-wal-fold");
    let path = dir.join("ccting-search-base-1.db");
    let building = dir.join("ccting-search-base-1.db.tmp");
    let wal = dir.join("ccting-search-base-1.db.tmp-wal");
    let calls = Cell::new(0);
    let wal_empty = Cell::new(false);
    let docs = [
        ("n1", "a.ts", tokens("alpha shared")),
        ("n2", "b.ts", tokens("beta shared shared")),
        ("n3", "c.ts", tokens("gamma alpha")),
    ];
    build_base_before_wal_check(&path, &docs, &|seen| {
        calls.set(calls.get() + 1);
        assert_eq!(seen, building);
        assert!(!dir.join("ccting-search-base-1.db.shard").exists());
        wal_empty.set(match std::fs::metadata(&wal) {
            Ok(metadata) => metadata.len() == 0,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
            Err(error) => panic!("cannot stat {}: {error}", wal.display()),
        });
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert!(wal_empty.get());
    assert_eq!(leftovers(&dir.path), Vec::<String>::new());
    match std::fs::metadata(dir.join("ccting-search-base-1.db-wal")) {
        Ok(metadata) => assert_eq!(metadata.len(), 0),
        Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::NotFound),
    }
    assert_eq!(kit_hits(&path, "alpha"), ["n1", "n3"]);
    assert_eq!(kit_hits(&path, "beta"), ["n2"]);
    assert_eq!(kit_hits(&path, "gamma"), ["n3"]);
    assert_eq!(kit_hits(&path, "shared"), ["n1", "n2"]);
    assert_eq!(kit_document_count(&path), docs.len());
}
