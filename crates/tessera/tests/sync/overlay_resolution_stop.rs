// codechi:test zit
use crate::support::{git, temp_tree, write};
use ::index::overlay::catch_up_overlay;
use ::index::{index_repo, IndexOptions, IndexPhase, NoSearchSink, ResolutionOutcome, INDEXED_AT_COMMIT_KEY};
use ::repo_state::GitVcs;
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::{IndexCompletion, Store};
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn zit_stopped_resolution_leaves_the_overlay_unfinished_until_next_sync() {
    let tree = temp_tree("overlay-resolution-stop");
    let root = tree.root.join("base");
    write(&root, "a.ts", "export function caller() {}\n");
    write(&root, "u.ts", "export function helper() {}\n");
    git(&root, &["init", "-q"]);
    write(&root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let options = IndexOptions {
        git: Some(&vcs),
        resolve: true,
        resolve_batch: 1,
        ..IndexOptions::default()
    };
    let base = Store::open_writer(&database_path(&root)).unwrap();
    assert!(index_repo(&root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap(), "HEAD"]);
    write(&worktree, "a.ts", "import { helper } from './u';\nexport function caller() { helper(); }\n");
    let cancel = AtomicBool::new(false);
    let (layer, result) = catch_up_overlay(
        &database_path(&worktree),
        Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs,
        &worktree,
        false,
        &options,
        &mut |progress| {
            if matches!(progress.phase, IndexPhase::Resolving) && progress.current > 0 {
                cancel.store(true, Ordering::SeqCst);
            }
        },
        Some(&cancel),
    )
    .unwrap();
    let result = result.unwrap();
    assert_eq!((result.success, result.cancelled), (false, true));
    assert_ne!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(layer.own_metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(""));
    let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
        panic!("resolution did not run: {:?}", result.extraction.resolution)
    };
    assert!(run.stopped);
    let pending = layer.counts().unwrap().pending_references;
    assert!(pending > 0 && pending < result.extraction.references_stored, "pending {pending} of {}", result.extraction.references_stored);
    drop(layer);

    let (layer, result) = catch_up_overlay(
        &database_path(&worktree),
        Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs,
        &worktree,
        false,
        &options,
        &mut |_| {},
        None,
    )
    .unwrap();
    let result = result.unwrap();
    assert_eq!((result.success, result.cancelled), (true, false));
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(layer.counts().unwrap().pending_references, 0);
}
