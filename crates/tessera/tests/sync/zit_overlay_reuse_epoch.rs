// codechi:test zit

use std::path::PathBuf;

use ::index::overlay::{catch_up_overlay, overlay_is_reusable};
use ::index::{index_repo, NoSearchSink};
use ::repo_state::GitVcs;
use ::store::schema::{BASE_CONTENT_EPOCH_KEY, CONTENT_EPOCH_KEY};
use ::store::{IndexCompletion, Store};

use crate::support::{git, options, temp_tree, write, TempTree};

struct Fixture {
    tree: TempTree,
    root: PathBuf,
    folder: PathBuf,
    base_path: PathBuf,
    layer_path: PathBuf,
}

impl Fixture {
    fn new(name: &str, legacy: bool, vcs: &GitVcs) -> (Self, Store) {
        let tree = temp_tree(name);
        let root = tree.root.join("base");
        let folder = tree.root.join("worktree");
        let base_path = tree.root.join("base.db");
        let layer_path = tree.root.join("layer.db");
        write(&root, "file.rs", "pub fn base() {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "base"]);
        git(&root, &["worktree", "add", "-q", "--detach", folder.to_str().unwrap(), "HEAD"]);
        let base = Store::open_writer(&base_path).unwrap();
        assert!(index_repo(&root, &base, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        drop(base);
        if legacy {
            let db = rusqlite::Connection::open(&base_path).unwrap();
            assert_eq!(db.execute("DELETE FROM project_metadata WHERE key = ?1", [CONTENT_EPOCH_KEY]).unwrap(), 1);
        }
        let (layer, result) = catch_up_overlay(&layer_path, Box::new(Store::open_reader(&base_path).unwrap()),
            vcs, &folder, true, &options(vcs), &mut |_| {}, None).unwrap();
        assert!(result.is_some_and(|result| result.success));
        assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
        (Self { tree, root, folder, base_path, layer_path }, layer)
    }

    fn base(&self) -> Store {
        Store::open_reader(&self.base_path).unwrap()
    }
}

#[test]
fn zit_overlay_reuse_follows_the_base_identity() {
    let vcs = GitVcs::default();
    let (f, layer) = Fixture::new("reuse-epoch", false, &vcs);
    let base = f.base();
    let revision = base.content_revision().unwrap();
    let epoch = base.metadata(CONTENT_EPOCH_KEY).unwrap();
    assert!(epoch.is_some());
    assert_eq!(layer.own_metadata(BASE_CONTENT_EPOCH_KEY).unwrap(), epoch);

    let replacement_path = f.tree.root.join("replacement.db");
    let replacement = Store::open_writer(&replacement_path).unwrap();
    assert!(index_repo(&f.root, &replacement, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    drop(replacement);
    let db = rusqlite::Connection::open(&replacement_path).unwrap();
    assert_eq!(db.execute("UPDATE project_metadata SET value = ?1 WHERE key = 'content_revision'", [revision.to_string()]).unwrap(), 1);
    drop(db);
    let replacement = Store::open_reader(&replacement_path).unwrap();
    let replacement_epoch = replacement.metadata(CONTENT_EPOCH_KEY).unwrap();
    assert_eq!(replacement.content_revision().unwrap(), revision);
    assert!(replacement_epoch.is_some());
    assert_ne!(replacement_epoch, epoch);

    assert!(overlay_is_reusable(&layer, &base, &vcs, &f.folder, true), "same base");
    assert!(!overlay_is_reusable(&layer, &replacement, &vcs, &f.folder, true), "replaced base, equal counter");

    let (legacy, legacy_layer) = Fixture::new("reuse-epoch-legacy", true, &vcs);
    let legacy_base = legacy.base();
    assert_eq!(legacy_base.metadata(CONTENT_EPOCH_KEY).unwrap(), None);
    assert_eq!(legacy_layer.own_metadata(BASE_CONTENT_EPOCH_KEY).unwrap(), None);
    assert!(overlay_is_reusable(&legacy_layer, &legacy_base, &vcs, &legacy.folder, true), "legacy, no epoch on either side");

    drop(layer);
    let (caught_up, _) = catch_up_overlay(&f.layer_path, Box::new(replacement), &vcs, &f.folder,
        true, &options(&vcs), &mut |_| {}, None).expect("catch-up over the replaced base");
    assert_eq!(caught_up.own_metadata(BASE_CONTENT_EPOCH_KEY).unwrap(), replacement_epoch, "catch-up over the replaced base");
}
