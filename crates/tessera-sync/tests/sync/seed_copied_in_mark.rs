//! A seed keeps its copied-in mark until catch-up finishes (server spec rule 55).

use std::path::{Path, PathBuf};

use ::builder_seed::seed_from_sibling;
use ::index_overlay::sync_base;
use ::index_build::index_repo;
use ::index_git::{indexed_dirty_paths, INDEXED_DIRTY_PATHS_KEY};
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ccvcslib::{GitVcs, Vcs};
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::database_path;
use ::store_handle::Store;

use crate::support::{git, temp_tree, write, TempTree};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

fn seeded(name: &str, dirty_source: bool, vcs: &GitVcs) -> (TempTree, PathBuf, Store) {
    let tree = temp_tree(name);
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    for path in ["a.rs", "b.rs", "c.rs", "d.rs"] {
        write(&source, path, "pub fn fixture() {}\n");
    }
    git(&source, &["init", "-q"]);
    write(&source, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    if dirty_source {
        write(&source, "a.rs", "pub fn already_indexed() {}\n");
    }
    let store = Store::open_writer(&database_path(&source)).unwrap();
    assert!(index_repo(&source, &store, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
    if dirty_source {
        write(&target, "a.rs", "pub fn already_indexed() {}\n");
    }
    for path in ["a.rs", "b.rs", "c.rs", "d.rs"] {
        let modified = std::fs::metadata(source.join(path)).unwrap().modified().unwrap();
        std::fs::File::options().write(true).open(target.join(path)).unwrap().set_modified(modified).unwrap();
    }
    for (from, to) in vcs.ignore_rule_files(&source).unwrap().iter().zip(vcs.ignore_rule_files(&target).unwrap()) {
        if from != &to {
            if let Ok(bytes) = std::fs::read(from) {
                std::fs::create_dir_all(to.parent().unwrap()).unwrap();
                std::fs::write(to, bytes).unwrap();
            }
        }
    }
    seed_from_sibling(&target, &source, None, None).unwrap();
    let store = Store::open_writer(&database_path(&target)).unwrap();
    (tree, target, store)
}

fn catch_up(target: &Path, store: &Store, vcs: &GitVcs) -> ::index_sync::SyncResult {
    sync_base(target, store, &mut None, vcs, &options(vcs), &mut |_| {}, None).unwrap()
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_seed_mark_holds_until_row_writing_catch_up_finishes", move || {
        let vcs = GitVcs::default();
        let (_tree, target, store) = seeded("copied-in-rows", false, &vcs);
        assert!(store.copied_in().unwrap(), "seed must mark the copied index");
        let before = store.write_count().unwrap();
        write(&target, "a.rs", "pub fn changed_after_seed() {}\n");
        let result = catch_up(&target, &store, &vcs);
        assert!(result.success, "{result:?}");
        assert_eq!(result.modified, ["a.rs"]);
        assert_eq!(store.write_count().unwrap(), before + 1);
        assert!(!store.copied_in().unwrap(), "finished catch-up must clear the mark");
    });

    cases.check("zit_seed_no_row_catch_up_with_changed_metadata_clears_mark", move || {
        let vcs = GitVcs::default();
        let (_tree, target, store) = seeded("copied-in-metadata", false, &vcs);
        assert!(store.copied_in().unwrap(), "seed must mark the copied index");
        let before_count = store.write_count().unwrap();
        let before_content = store.content_revision().unwrap();
        let before_dirty = store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap();
        write(&target, "notes.txt", "not an indexed source file\n");
        let result = catch_up(&target, &store, &vcs);
        assert!(result.success, "{result:?}");
        assert_eq!(store.write_count().unwrap(), before_count);
        assert_eq!(store.content_revision().unwrap(), before_content);
        assert_ne!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap(), before_dirty);
        let head = git(&target, &["rev-parse", "HEAD"]);
        assert_eq!(indexed_dirty_paths(&store, &head).unwrap(), Some(vec!["notes.txt".to_string()]));
        assert!(!store.copied_in().unwrap(), "metadata-only catch-up must clear the mark");
    });

    cases.check("zit_seed_same_revision_unchanged_catch_up_clears_mark", move || {
        let vcs = GitVcs::default();
        let (_tree, target, store) = seeded("copied-in-unchanged", false, &vcs);
        assert!(store.copied_in().unwrap(), "seed must mark the copied index");
        let before_count = store.write_count().unwrap();
        let before_content = store.content_revision().unwrap();
        let before_commit = store.metadata(INDEXED_AT_COMMIT_KEY).unwrap();
        let before_dirty = store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap();
        assert_eq!(before_commit.as_deref(), Some(git(&target, &["rev-parse", "HEAD"]).as_str()));
        let result = catch_up(&target, &store, &vcs);
        assert!(result.success, "{result:?}");
        assert_eq!(store.write_count().unwrap(), before_count);
        assert_eq!(store.content_revision().unwrap(), before_content);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), before_commit);
        assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap(), before_dirty);
        assert!(!store.copied_in().unwrap(), "unchanged catch-up must clear the mark");
    });

    cases.check("zit_seed_no_row_fold_clears_mark", move || {
        let vcs = GitVcs::default();
        let (_tree, target, store) = seeded("copied-in-fold", true, &vcs);
        assert!(store.copied_in().unwrap(), "seed must mark the copied index");
        assert!(store.nodes_by_name("already_indexed").unwrap().len() > 0);
        let before_count = store.write_count().unwrap();
        let before_content = store.content_revision().unwrap();
        git(&target, &["add", "a.rs"]);
        git(&target, &["commit", "-q", "-m", "commit indexed edit"]);
        let head = git(&target, &["rev-parse", "HEAD"]);
        let result = catch_up(&target, &store, &vcs);
        assert!(result.success, "{result:?}");
        assert!(result.files_checked < 4, "fold checked the whole tree: {result:?}");
        assert_eq!(store.write_count().unwrap(), before_count);
        assert_eq!(store.content_revision().unwrap(), before_content);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
        assert_eq!(indexed_dirty_paths(&store, &head).unwrap(), Some(Vec::new()));
        assert!(!store.copied_in().unwrap(), "no-row fold must clear the mark");
    });
}
