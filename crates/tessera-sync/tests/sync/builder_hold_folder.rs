//! Folder-scoped holds through a client and a real builder child.

use std::path::Path;

use index_data::ProjectKind;
use ::builder_protocol::{EnsureOutcome, InitAnswer};
use ::builder_process_client::{BuilderClient, LayerReadiness};
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::{database_path, database_path_in};
use ::store_handle::Store;

use crate::builder_process_support::{client_options, wait_for, BUILDER_NO_WATCH, LIMIT};
use crate::support::{git, temp_tree, write};
use crate::test_client::TestClient;

const ALT: Option<&str> = Some("cg-alt");

fn client(state: &Path, watch: bool) -> TestClient {
    let mut options = client_options(state, LIMIT);
    if !watch {
        options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    }
    TestClient::start(options)
}

fn init_and_hold(client: &BuilderClient, root: &str, folder: Option<&str>) {
    let answer = client.init_in(root, folder).unwrap();
    assert!(matches!(answer, InitAnswer::Built { .. }), "{folder:?}: {answer:?}");
    assert_eq!(client.ensure_in(root, None, folder), EnsureOutcome::Ready { root: root.into() });
    client.caught_up_in(root, folder);
}

fn has_file(root: &Path, folder: Option<&str>, path: &str) -> bool {
    Store::open_reader(&database_path_in(root, folder)).unwrap().file_by_path(path).unwrap().is_some()
}

fn release_cases(cases: &mut crate::Cases) {
    for (name, released, remaining) in [
        ("zit_release_named_keeps_default", ALT, None),
        ("zit_release_default_keeps_named", None, ALT),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"), false);
            let client = guard.client.as_ref().unwrap();
            for folder in [None, ALT] {
                init_and_hold(client, root, folder);
                assert!(wait_for(|| client.freshness_in(root, folder).is_some()), "{folder:?}");
            }
            client.release_in(root, released);
            assert!(client.freshness_in(root, released).is_none());
            assert!(client.freshness_in(root, remaining).is_some());
            write(&repo, "src/after_release.rs", "pub fn after_release() {}\n");
            client.sync_result_in(root, remaining).unwrap();
            assert!(has_file(&repo, remaining, "src/after_release.rs"));
            assert!(!has_file(&repo, released, "src/after_release.rs"));
        });
    }
}

mod folders;

pub(crate) fn cases(cases: &mut crate::Cases) {
    folders::cases(cases);
}

/// A named folder must filter its own writes while watching real source edits.
#[test]
fn zit_named_watcher_skips_its_folder_but_syncs_source() {
    let tree = temp_tree("hold-folder-watch-skip");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_str().unwrap();
    let guard = client(&tree.root.join("state"), true);
    let client = guard.client.as_ref().unwrap();
    init_and_hold(client, root, ALT);
    assert!(wait_for(|| client.freshness_in(root, ALT).is_some_and(|f| f.watching)));
    std::fs::remove_file(repo.join("cg-alt/.gitignore")).unwrap();
    // FSEvents can lose the first write on a newly watched stream. As in watch-sync validation,
    // reapply the same edit, still requiring the real watcher to update the store on its own.
    let edit = || {
        write(&repo, "cg-alt/stray2.rs", "pub fn stray2() {}\n");
        write(&repo, "src/w.rs", "pub fn watched() {}\n");
    };
    for _ in 0..3 {
        edit();
        let until = std::time::Instant::now() + std::time::Duration::from_millis(800);
        while !has_file(&repo, ALT, "src/w.rs") && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        if has_file(&repo, ALT, "src/w.rs") { break; }
    }
    assert!(wait_for(|| has_file(&repo, ALT, "src/w.rs")), "watcher did not sync src/w.rs");
    assert!(!has_file(&repo, ALT, "cg-alt/stray2.rs"));
    let fresh = client.freshness_in(root, ALT).unwrap();
    assert!(!fresh.pending_files.iter().any(|path| path == "cg-alt/stray2.rs"), "{fresh:?}");
}
