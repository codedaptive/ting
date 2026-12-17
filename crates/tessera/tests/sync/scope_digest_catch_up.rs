// codechi:test rit
//! Rule 11, Scope files: catch-up sees ignore-rule edits made while nothing watched.

use std::io::Write;
use std::path::Path;

use ::index::overlay::sync_base;
use ::index::{index_repo, IndexOptions, NoSearchSink, SCOPE_DIGEST_KEY};
use ::repo_state::{GitVcs, Vcs};
use ::store::{location::database_path, Store};

use crate::support::{git, snapshot, temp_tree, write};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

fn fixture(root: &Path, vcs: &GitVcs, excludes: Option<&Path>) -> Store {
    write(root, "edit.rs", "pub fn edit() {}\n");
    write(root, "one.rs", "pub fn one() {}\n");
    write(root, "gen.rs", "pub fn generated() {}\n");
    git(root, &["init", "-q"]);
    if let Some(excludes) = excludes {
        git(root, &["config", "core.excludesFile", excludes.to_str().unwrap()]);
    }
    git(root, &["add", "edit.rs", "one.rs", "gen.rs"]);
    git(root, &["commit", "-q", "-m", "fixture"]);
    let store = Store::open_writer(&database_path(root)).unwrap();
    assert!(index_repo(root, &store, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert!(store.file_by_path("gen.rs").unwrap().is_some());
    store
}

fn files(store: &Store) -> Vec<(String, String, ::shared::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter().map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn answers(store: &Store) -> Vec<String> {
    let records: std::collections::HashSet<String> = store.all_files().unwrap().iter().map(|f| format!("{f:?}")).collect();
    snapshot(store).into_iter().filter(|row| !records.contains(row)).collect()
}

fn catch_up_and_compare(root: &Path, cold_path: &Path, store: &Store, vcs: &GitVcs) {
    write(root, "edit.rs", "pub fn edited() {}\n");
    let cold = Store::open_writer(cold_path).unwrap();
    assert!(index_repo(root, &cold, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert!(cold.file_by_path("gen.rs").unwrap().is_none(), "cold build included excluded gen.rs");

    let result = sync_base(root, store, &mut None, vcs, &options(vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(store.file_by_path("gen.rs").unwrap().is_none(), "excluded gen.rs remains indexed after catch-up");
    assert_eq!(files(store), files(&cold));
    assert_eq!(answers(store), answers(&cold));
}

#[test]
fn zit_a_catch_up_sees_an_info_exclude_edit_made_while_nothing_watched() {
    let tree = temp_tree("scope-info-exclude-catch-up");
    let root = tree.root.join("repo");
    let vcs = GitVcs::default();
    let store = fixture(&root, &vcs, None);
    let exclude = vcs.ignore_rule_files(&root).unwrap().remove(0);
    std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(exclude).unwrap();
    writeln!(file, "gen.rs").unwrap();
    drop(file);
    catch_up_and_compare(&root, &tree.root.join("cold.db"), &store, &vcs);
}

#[test]
fn zit_a_catch_up_sees_a_core_excludes_file_edit_made_while_nothing_watched() {
    let tree = temp_tree("scope-core-excludes-catch-up");
    let root = tree.root.join("repo");
    let excludes = tree.root.join("global-excludes");
    let vcs = GitVcs::default();
    let store = fixture(&root, &vcs, Some(&excludes));
    std::fs::write(excludes, "gen.rs\n").unwrap();
    catch_up_and_compare(&root, &tree.root.join("cold.db"), &store, &vcs);
}

#[test]
fn zit_scope_digest_tracked_root_ignore_edit() {
    let tree = temp_tree("scope-root-ignore");
    let root = tree.root.join("repo");
    let vcs = GitVcs::default();
    let store = fixture(&root, &vcs, None);
    write(&root, ".gitignore", "# tracked scope\n");
    git(&root, &["add", ".gitignore"]);
    git(&root, &["commit", "-q", "-m", "track scope"]);
    sync_base(&root, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    write(&root, ".gitignore", "gen.rs\n");
    catch_up_and_compare(&root, &tree.root.join("cold.db"), &store, &vcs);
}

#[test]
fn zit_scope_digest_bytes_are_pinned() {
    let cases = [
        (
            "plain root",
            false,
            false,
            "own\n",
            "ccting.json\0absent\0.gitignore\0absent\0rule\x004\0own\nrule\x007\0global\n",
        ),
        (
            "linked, different excludes",
            true,
            false,
            "own\n",
            "ccting.json\0absent\0.gitignore\0absent\0rule\x004\0own\nrule\x007\0global\ncommon-exclude\x005\0main\n",
        ),
        (
            "linked, identical excludes",
            true,
            false,
            "main\n",
            "ccting.json\0absent\0.gitignore\0absent\0rule\x005\0main\nrule\x007\0global\n",
        ),
        (
            "subfolder root",
            false,
            true,
            "main\n",
            "ccting.json\0absent\0.gitignore\0absent\0rule\x007\0global\ncommon-exclude\x005\0main\n",
        ),
    ];
    for (name, linked, subfolder, own, framed) in cases {
        let tree = temp_tree("scope-digest-bytes");
        let repo = tree.root.join("repo");
        write(&repo, "sub/keep.rs", "pub fn keep() {}\n");
        git(&repo, &["init", "-q"]);
        let global = tree.root.join("global-excludes");
        std::fs::write(&global, "global\n").unwrap();
        git(&repo, &["config", "core.excludesFile", global.to_str().unwrap()]);
        write(&repo, ".git/info/exclude", if linked { "main\n" } else { own });
        git(&repo, &["add", "sub/keep.rs"]);
        git(&repo, &["commit", "-q", "-m", "fixture"]);
        let root = if linked {
            let root = tree.root.join("linked");
            git(&repo, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
            let exclude = GitVcs::default().ignore_rule_files(&root).unwrap().remove(0);
            std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
            std::fs::write(exclude, own).unwrap();
            root
        } else if subfolder {
            repo.join("sub")
        } else {
            repo
        };
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let vcs = GitVcs::default();
        let result = index_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None)
            .unwrap_or_else(|error| panic!("{name}: index_repo failed: {error}"));
        assert!(result.success, "{name}: {result:?}");
        assert_eq!(store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap(), ::source_files::hash_content(framed), "{name}");
    }
}

#[test]
fn zit_scope_digest_linked_worktree_common_exclude() {
    let tree = temp_tree("scope-worktree-common");
    let root = tree.root.join("repo");
    write(&root, "keep.rs", "pub fn keep() {}\n");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "keep.rs"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let linked = tree.root.join("linked");
    git(&root, &["worktree", "add", "-q", "--detach", linked.to_str().unwrap(), "HEAD"]);
    write(&linked, "generated.rs", "pub fn generated() {}\n");
    let vcs = GitVcs::default();
    let store = Store::open_writer(&tree.root.join("linked.db")).unwrap();
    assert!(index_repo(&linked, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert!(store.file_by_path("generated.rs").unwrap().is_some());
    let before = store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap();
    write(&root, ".git/info/exclude", "generated.rs\n");
    assert!(sync_base(&linked, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap().success);
    assert_ne!(store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap(), before, "common exclude must change the stored digest");
    assert!(store.file_by_path("generated.rs").unwrap().is_none());
}
