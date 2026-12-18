// codechi:test zit

use std::path::PathBuf;
use std::time::Duration;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{EnsureOutcome, PathsSync, SyncAnswer};
use ::builder_process::BuilderClient;
use ::index::overlay::build_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::{count_changes_since_index, ChangesSinceIndexOptions, GitVcs, PendingChangeCounts, Revision};
use ::store::{location::database_path, LayeredStore, NodeReads, Store};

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
        write(&base, "src/a.rs", "pub fn committed_a() {}\n");
        write(&base, "src/b.rs", "pub fn committed_b() {}\n");
        git(&base, &["init", "-q"]);
        git(&base, &["add", "."]);
        git(&base, &["commit", "-q", "-m", "base"]);
        let revision = git(&base, &["rev-parse", "HEAD"]);
        git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        write(&layer, "src/b.rs", "pub fn committed_b() {}\npub fn held_b() {}\n");
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), ..Default::default() };
        let store = Store::open_writer(&database_path(&base)).unwrap();
        assert!(index_repo(&base, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let reader = Box::new(Store::open_reader(&database_path(&base)).unwrap());
        let overlay = LayeredStore::create(&database_path(&layer), reader).unwrap();
        let (_, result) = build_overlay(overlay, store.content_revision().unwrap(), &vcs, &layer,
            &Revision(revision), &options, &mut |_| {}, None).unwrap();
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

    fn reader(&self) -> LayeredStore {
        LayeredStore::open_reader(&database_path(&self.layer),
            Box::new(Store::open_reader(&database_path(&self.base)).unwrap())).unwrap()
    }

    fn sync(&self) -> SyncAnswer {
        self.builder().sync_result(self.root()).unwrap().unwrap()
    }

    fn named(&self, path: &str) {
        assert_eq!(self.builder().sync_paths(self.root(), &[path.into()]).unwrap(), PathsSync {
            accepted: vec![path.into()], refused: vec![], changed: 1,
        });
    }
}

fn one_file(answer: &SyncAnswer, added: &[&str], modified: &[&str]) {
    assert!(answer.success && !answer.cancelled, "{answer:?}");
    assert_eq!(answer.added, added.iter().map(|path| path.to_string()).collect::<Vec<_>>());
    assert_eq!(answer.modified, modified.iter().map(|path| path.to_string()).collect::<Vec<_>>());
    assert!(answer.removed.is_empty(), "{answer:?}");
    assert!(answer.failed.is_empty(), "{answer:?}");
    assert_eq!(answer.extraction.files_indexed, 1, "{answer:?}");
}

#[test]
fn zit_overlay_one_file_sync_adds_one_and_is_fresh() {
    let f = Fixture::new("overlay-one-file-add");
    write(&f.layer, "src/new.rs", "pub fn newly_added() {}\n");
    one_file(&f.sync(), &["src/new.rs"], &[]);
    let reader = f.reader();
    assert!(reader.nodes_by_file("src/new.rs").unwrap().iter().any(|n| n.name == "newly_added"));
    assert_eq!(count_changes_since_index(&f.layer, &reader, &ChangesSinceIndexOptions::default().scan).unwrap(),
        PendingChangeCounts { added: 0, modified: 0, removed: 0 });
}

fn revert_case(name: &str, named_first: bool) {
    let f = Fixture::new(name);
    write(&f.layer, "src/a.rs", "pub fn edited_a() {}\n");
    if named_first {
        f.named("src/a.rs");
    } else {
        one_file(&f.sync(), &[], &["src/a.rs"]);
    }
    assert!(f.reader().nodes_by_file("src/a.rs").unwrap().iter().any(|n| n.name == "edited_a"));
    git(&f.layer, &["checkout", "--", "src/a.rs"]);
    one_file(&f.sync(), &[], &["src/a.rs"]);
    let nodes = f.reader().nodes_by_file("src/a.rs").unwrap();
    assert!(nodes.iter().any(|n| n.name == "committed_a"));
    assert!(!nodes.iter().any(|n| n.name == "edited_a"));
}

#[test]
fn zit_overlay_one_file_sync_reverted_after_sync() {
    revert_case("overlay-revert-sync", false);
}

#[test]
fn zit_overlay_one_file_sync_reverted_after_watch_sync() {
    revert_case("overlay-revert-watch", true);
}

#[test]
fn zit_overlay_one_file_sync_watch_reads_only_named_path() {
    let f = Fixture::new("overlay-watch-named-only");
    write(&f.layer, "src/a.rs", "pub fn edited_a() {}\n");
    write(&f.layer, "src/b.rs", "pub fn edited_b() {}\n");
    f.named("src/a.rs");
    let reader = f.reader();
    assert!(reader.nodes_by_file("src/a.rs").unwrap().iter().any(|n| n.name == "edited_a"));
    let b = reader.nodes_by_file("src/b.rs").unwrap();
    assert!(b.iter().any(|n| n.name == "committed_b"));
    assert!(!b.iter().any(|n| n.name == "edited_b"));
}
