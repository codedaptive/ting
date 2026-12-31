// codechi:test zit
use std::time::Instant;

use ::builder::EnsureOutcome;
use ::store::location::{DEFAULT_INDEX_DIR, GITIGNORE_CONTENT};

use crate::builder_process_support::{client_options, index, job_ended_ok, BUILDER_NO_WATCH, LIMIT};
use crate::builder_service_support::EVENT_HANG_GUARD;
use crate::support::{temp_tree, write};
use crate::test_client::TestClient;

#[test]
fn zit_background_first_build_writes_gitignore() {
    let tree = temp_tree("gitignore-background-build");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let state = tree.root.join("state");
    let mut options = client_options(&state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();

    assert_eq!(client.ensure_in(&root, Some(&root), None), EnsureOutcome::Building { root: root.clone() });
    let deadline = Instant::now() + EVENT_HANG_GUARD;
    while !job_ended_ok(&state, "cold-build", &root) {
        assert!(Instant::now() < deadline, "cold build did not finish");
        std::thread::yield_now();
    }
    assert_eq!(
        std::fs::read(repo.join(DEFAULT_INDEX_DIR).join(".gitignore")).ok().as_deref(),
        Some(GITIGNORE_CONTENT.as_bytes())
    );
}

#[test]
fn zit_index_writes_gitignore() {
    let tree = temp_tree("gitignore-index");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let path = repo.join(DEFAULT_INDEX_DIR).join(".gitignore");
    if path.exists() {
        std::fs::remove_file(&path).unwrap();
    }
    let mut options = client_options(&tree.root.join("state"), LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();

    assert!(client.index(&repo.to_string_lossy(), false).unwrap().success);
    assert_eq!(std::fs::read(&path).ok().as_deref(), Some(GITIGNORE_CONTENT.as_bytes()));
}

macro_rules! open_case {
    ($name:ident, $existing:expr, $expected:expr) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            index(&repo);
            let path = repo.join(DEFAULT_INDEX_DIR).join(".gitignore");
            if path.exists() {
                std::fs::remove_file(&path).unwrap();
            }
            if let Some(bytes) = $existing {
                std::fs::write(&path, bytes).unwrap();
            }
            let root = repo.to_string_lossy().into_owned();
            let mut options = client_options(&tree.root.join("state"), LIMIT);
            options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
            let guard = TestClient::start(options);
            let client = guard.client.as_ref().unwrap();

            assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });
            client.caught_up(&root);
            assert_eq!(std::fs::read(&path).ok().as_deref(), Some($expected));
        }
    };
}

open_case!(zit_open_writes_gitignore, None::<&[u8]>, GITIGNORE_CONTENT.as_bytes());
open_case!(zit_open_preserves_existing_gitignore, Some(&b"custom\n\xff"[..]), &b"custom\n\xff"[..]);
