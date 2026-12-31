// codechi:test zit
use ::index::overlay::{build_overlay, catch_up_overlay, overlay_currency_of, sync_base, OverlayCurrency, OverlayError, LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use ::index::{index_repo, NoSearchSink, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::{GitVcs, Revision};
use ::store::{location::database_path, IndexCompletion, LayeredStore, OverlayBase, Store};
use rusqlite::OptionalExtension;

use crate::support::{git, options, temp_tree, write};

#[test]
fn zit_catch_up_repin_writes_the_incomplete_mark_in_the_same_write() {
    let mut failed = Vec::new();
    for (name, moved_base, trigger, error) in [
        ("cut-at-mark", "pub fn changed() {}\n", "CREATE TRIGGER test_cut_mark BEFORE INSERT ON project_metadata WHEN NEW.key = 'index_incomplete' BEGIN SELECT RAISE(FAIL, 'cut at mark'); END;", "cut at mark"),
        ("cut-at-first-row", "pub fn own_before() {}\n", "CREATE TRIGGER test_cut_row BEFORE DELETE ON nodes BEGIN SELECT RAISE(FAIL, 'cut at first row'); END;", "cut at first row"),
    ] {
        if std::panic::catch_unwind(|| catch_up_cut(name, moved_base, trigger, error)).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

fn catch_up_cut(name: &str, moved_base: &str, trigger: &str, expected_error: &str) {
    let tree = temp_tree(name);
    let root = tree.root.join("base");
    write(&root, "file.rs", "pub fn original() {}\n");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap()]);
    let base_db = database_path(&root);
    let layer_db = database_path(&worktree);
    std::fs::create_dir_all(base_db.parent().unwrap()).unwrap();
    std::fs::create_dir_all(layer_db.parent().unwrap()).unwrap();
    let vcs = GitVcs::default();
    let base = Store::open_writer(&base_db).unwrap();
    assert!(index_repo(&root, &base, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let old_revision = base.content_revision().unwrap();
    let commit = Revision(git(&root, &["rev-parse", "HEAD"]));
    let layer = LayeredStore::create(&layer_db, Box::new(Store::open_reader(&base_db).unwrap())).unwrap();
    write(&worktree, "file.rs", "pub fn own_before() {}\n");
    let (layer, build) = build_overlay(layer, old_revision, &vcs, &worktree, &commit, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(build.success);
    assert!(layer.own_metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().is_some());
    assert!(layer.own_metadata(LAYER_SCOPE_DIGEST_KEY).unwrap().is_some_and(|digest| !digest.is_empty()));
    drop(layer);

    write(&root, "file.rs", moved_base);
    git(&root, &["add", "file.rs"]);
    git(&root, &["commit", "-q", "-m", "move base"]);
    assert!(sync_base(&root, &base, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap().success);
    assert_ne!(base.content_revision().unwrap(), old_revision);

    let raw = rusqlite::Connection::open(&layer_db).unwrap();
    let metadata = |key: &str| -> Option<String> {
        raw.query_row("SELECT value FROM project_metadata WHERE key = ?1", [key], |row| row.get(0)).optional().unwrap()
    };
    let old_pin = metadata("base_content_revision");
    let old_build = metadata(OVERLAY_BUILD_KEY);
    let rows = || -> Vec<Vec<rusqlite::types::Value>> {
        raw.prepare("SELECT * FROM nodes ORDER BY id").unwrap()
            .query_map([], |row| (0..row.as_ref().column_count()).map(|i| row.get(i)).collect())
            .unwrap().map(Result::unwrap).collect()
    };
    let old_rows = rows();
    assert_eq!(raw.query_row("SELECT COUNT(*) FROM nodes WHERE name = 'own_before'", [], |row| row.get::<_, i64>(0)).unwrap(), 1);
    assert_eq!(old_pin.as_deref(), Some(old_revision.to_string().as_str()));
    assert_ne!(old_build.as_deref(), Some("1"));
    raw.execute_batch(trigger).unwrap();

    let result = catch_up_overlay(&layer_db, &|| Ok(Box::new(Store::open_reader(&base_db).unwrap())), &vcs, &worktree, &options(&vcs), &mut |_| {}, None);
    let error = match result {
        Err(OverlayError::Store(error)) => error,
        Err(error) => panic!("{name}: unexpected error: {error:?}"),
        Ok(_) => panic!("{name}: expected store error"),
    };
    assert!(format!("{error:?}").contains(expected_error), "{name}: {error:?}");
    let layer = LayeredStore::open_reader(&layer_db, Box::new(Store::open_reader(&base_db).unwrap())).unwrap();
    if name == "cut-at-mark" {
        assert_eq!(
            (metadata("base_content_revision"), metadata(OVERLAY_BUILD_KEY).as_deref() == Some("1"), overlay_currency_of(&layer).unwrap()),
            (old_pin, false, OverlayCurrency::Stale),
            "{name}"
        );
    } else {
        assert_eq!(metadata("base_content_revision"), old_pin, "{name}");
        assert_eq!((&layer as &dyn OverlayBase).layer_stamps().unwrap()[0].1.completion, IndexCompletion::Complete, "{name}");
        assert_eq!(metadata(OVERLAY_BUILD_KEY), old_build, "{name}");
        assert_eq!(rows(), old_rows, "{name}");
        assert_eq!(overlay_currency_of(&layer).unwrap(), OverlayCurrency::Stale, "{name}");
        assert!(!layer_db.parent().unwrap().join("rebuild").exists(), "{name}");
    }
}
