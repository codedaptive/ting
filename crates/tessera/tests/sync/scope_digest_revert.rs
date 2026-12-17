// codechi:test rit
//! Whole-tree syncs record scope changes and catch-up handles no-row folds.

use std::path::Path;

use ::index::overlay::{sync_base, FOLD_IN_KEY};
use ::index::project_index::sync_project_with_store;
use ::index::{index_repo, sync_paths, sync_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY, SCOPE_DIGEST_KEY};
use ::repo_state::GitVcs;
use ::store::{IndexCompletion, Store};
use ::watcher::ChangeSet;

use crate::support::{git, temp_tree, write};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

fn repository(root: &Path, db: &Path, vcs: &GitVcs) -> Store {
    write(root, "keep.rs", "pub fn keep() {}\n");
    write(root, "note.bin", "one\n");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "base"]);
    let store = Store::open_writer(db).unwrap();
    assert!(index_repo(root, &store, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    store
}

macro_rules! revert_case {
    ($name:ident, $entry:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn zit_scope_digest_revert_after_owned_whole_tree_sync() {
                let tree = temp_tree(stringify!($name));
                let root = tree.root.join("repo");
                write(&root, "keep.rs", "pub fn keep() {}\n");
                write(&root, "gen.rs", "pub fn generated() {}\n");
                git(&root, &["init", "-q"]);
                git(&root, &["add", "keep.rs", "gen.rs"]);
                git(&root, &["commit", "-q", "-m", "base"]);
                write(&root, ".git/info/exclude", "gen.rs\n");
                let vcs = GitVcs::default();
                let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
                assert!(index_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
                assert!(store.file_by_path("gen.rs").unwrap().is_none());
                let digest_a = store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap();
                write(&root, ".git/info/exclude", "# included\n");
                let changes = ChangeSet { full_rescan: true, ..ChangeSet::default() };
                let opts = IndexOptions { git: if $entry == 2 { None } else { Some(&vcs) }, ..options(&vcs) };
                let result = match $entry {
                    0 | 2 => sync_paths(&root, &store, &changes, &opts, None, &mut NoSearchSink, &mut |_| {}, None).unwrap(),
                    1 => sync_repo(&root, &store, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap(),
                    _ => sync_project_with_store(&root, &store, &mut None, &changes, &opts, &mut |_| {}, None).unwrap(),
                };
                assert!(result.success);
                assert!(store.file_by_path("gen.rs").unwrap().is_some());
                let digest_b = store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap_or_default();
                write(&root, ".git/info/exclude", "gen.rs\n");
                assert!(sync_base(&root, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap().success);
                assert!(store.file_by_path("gen.rs").unwrap().is_none(), "reverted scope must remove the newly excluded row");
                if $entry == 2 {
                    assert!(digest_b.is_empty(), "a whole-tree sync without git must clear the old digest");
                } else {
                    assert!(!digest_b.is_empty());
                    assert_ne!(digest_b, digest_a, "a whole-tree sync with git must record the new scope");
                }
            }
        }
    };
}
revert_case!(paths_git, 0);
revert_case!(repo_git, 1);
revert_case!(paths_without_git, 2);
revert_case!(project_git, 3);

macro_rules! fold_case {
    ($name:ident, $resumed:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn zit_scope_digest_no_row_catch_up() {
                let tree = temp_tree(stringify!($name));
                let root = tree.root.join("repo");
                let vcs = GitVcs::default();
                let store = repository(&root, &tree.root.join("index.db"), &vcs);
                let before = store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap();
                let old = git(&root, &["rev-parse", "HEAD"]);
                let count = store.write_count().unwrap();
                write(&root, ".git/info/exclude", "matches-nothing.rs\n");
                write(&root, "note.bin", "two\n");
                git(&root, &["add", "note.bin"]);
                git(&root, &["commit", "-q", "-m", "non-indexed change"]);
                let head = git(&root, &["rev-parse", "HEAD"]);
                if $resumed {
                    store.set_metadata(FOLD_IN_KEY, &serde_json::json!({"from": old, "paths": []}).to_string(), 1_000).unwrap();
                    store.begin_index_job(1_000).unwrap();
                    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
                }
                assert!(sync_base(&root, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap().success);
                assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
                assert_eq!(store.write_count().unwrap(), count + u64::from($resumed));
                assert!(store.metadata(FOLD_IN_KEY).unwrap().unwrap_or_default().is_empty());
                assert_ne!(store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap(), before);
                assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
            }
        }
    };
}
fold_case!(unmarked, false);
fold_case!(resumed, true);
