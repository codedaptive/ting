// codechi:test zit

#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::time::Duration;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::EnsureOutcome;
use ::builder_process::BuilderClient;
use ::index::overlay::build_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::{count_changes_since_index, ChangesSinceIndexOptions, GitVcs, PendingChangeCounts, Revision};
use ::store::{location::database_path, LayeredStore, Store};
use ::tool_support::checkpoint::fresh_checkpoint;
use ::tool_support::project::IndexedProject;

use crate::builder_process_support::{client_options, BUILDER_NO_WATCH};
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_client::TestClient;

struct Fixture {
    client: TestClient,
    layer: PathBuf,
    base: PathBuf,
    _tree: TempTree,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let tree = temp_tree(name);
        let base = tree.root.join("base");
        let layer = tree.root.join("layer");
        let state = tree.root.join("state");
        write(&base, "a.py", "def original():\n    pass\n");
        symlink("a.py", base.join("link.py")).unwrap();
        git(&base, &["init", "-q"]);
        git(&base, &["add", "."]);
        git(&base, &["commit", "-q", "-m", "base"]);
        let revision = Revision(git(&base, &["rev-parse", "HEAD"]));
        git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), ..Default::default() };
        let store = Store::open_writer(&database_path(&base)).unwrap();
        assert!(index_repo(&base, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let reader = Box::new(Store::open_reader(&database_path(&base)).unwrap());
        let overlay = LayeredStore::create(&database_path(&layer), reader).unwrap();
        let (_, result) = build_overlay(overlay, store.content_revision().unwrap(), &vcs, &layer,
            &revision, &options, &mut |_| {}, None).unwrap();
        assert!(result.success);
        store.close().unwrap();
        register_project_over(&state, &layer, &RegisterOptions {
            base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
        }, &vcs).unwrap();
        let mut options = client_options(&state, Duration::from_secs(20));
        options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
        let client = TestClient::start(options);
        let root = layer.to_str().unwrap();
        let builder = client.client.as_ref().unwrap();
        assert_eq!(builder.ensure(root, None), EnsureOutcome::Ready { root: root.into() });
        builder.caught_up(root);
        Self { client, layer, base, _tree: tree }
    }

    fn builder(&self) -> &BuilderClient {
        self.client.client.as_ref().unwrap()
    }

    fn root(&self) -> &str {
        self.layer.to_str().unwrap()
    }

    fn pending(&self) -> PendingChangeCounts {
        let reader = LayeredStore::open_reader(&database_path(&self.layer),
            Box::new(Store::open_reader(&database_path(&self.base)).unwrap())).unwrap();
        count_changes_since_index(&self.layer, &reader, &ChangesSinceIndexOptions::default().scan).unwrap()
    }
}

#[test]
fn zit_overlay_full_sync_refreshes_symlink_target_and_checkpoint() {
    let f = Fixture::new("overlay-symlink-full");
    write(&f.layer, "a.py", "def committed_change():\n    pass\n");
    git(&f.layer, &["add", "a.py"]);
    git(&f.layer, &["commit", "-q", "-m", "change target"]);
    write(&f.layer, "tool", "extensionless\n");
    write(&f.layer, "cfg.toml", "name = \"config\"\n");
    let answer = f.builder().sync_result(f.root()).unwrap().unwrap();
    assert!(answer.success && !answer.cancelled, "{answer:?}");
    assert_eq!(f.pending(), PendingChangeCounts { added: 0, modified: 0, removed: 0 });
    let project = IndexedProject::open_overlay(&f.layer, &[f.base.clone()]).unwrap();
    let checkpoint = fresh_checkpoint(&project, None);
    assert_eq!(checkpoint.pending, Some(0));
    assert!(checkpoint.fresh, "{checkpoint:?}");
    write(&f.layer, "a.py", "def unsynced_change():\n    pass\n");
    assert_eq!(f.pending(), PendingChangeCounts { added: 0, modified: 2, removed: 0 });
}

#[test]
fn zit_overlay_named_sync_refreshes_symlink_target() {
    let f = Fixture::new("overlay-symlink-named");
    write(&f.layer, "a.py", "def watched_change():\n    pass\n");
    let answer = f.builder().sync_paths(f.root(), &["a.py".into()]).unwrap();
    assert_eq!(answer.accepted, vec!["a.py".to_string()]);
    assert!(answer.refused.is_empty(), "{answer:?}");
    assert_eq!(f.pending(), PendingChangeCounts { added: 0, modified: 0, removed: 0 });
}
