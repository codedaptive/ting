// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::index::overlay::catch_up_overlay;
use ::index::{index_repo, IndexOptions, IndexPhase, NoSearchSink};
use ::repo_state::GitVcs;
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::{IndexCompletion, LayeredStore, Store};
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write, TempTree};

const CONFIG: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]}}}"#;
const CARGO: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

struct Fixture {
    tree: TempTree,
    root: PathBuf,
    folder: PathBuf,
    fresh: PathBuf,
    base: Option<Store>,
}

fn answers(store: &Store, failed_only: bool) -> Vec<String> {
    let kinds: Vec<_> = EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind))
        .chain([ReferenceKind::FunctionRef]).collect();
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
        if !failed_only {
            rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|edge| format!("{edge:?}")));
        }
        let refs = if failed_only {
            store.failed_references_from_nodes(&ids, &kinds).unwrap()
        } else {
            store.references_from_nodes(&ids, &kinds).unwrap()
        };
        rows.extend(refs.into_iter().map(|r| format!("{:?}", UnresolvedReference { row_id: None, ..r })));
    }
    rows.sort();
    rows
}

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { git: Some(vcs), resolve: true, resolve_batch: 1, threads: 1, parallel_resolve: false, ..IndexOptions::default() }
}

fn add_worktree(base: &Path, folder: &Path, cargo: bool) {
    git(base, &["worktree", "add", "-q", "--detach", folder.to_str().unwrap(), "HEAD"]);
    if cargo {
        write(folder, "Cargo.toml", &format!("{CARGO}\n[dependencies]\nserde = \"1\"\n"));
    } else {
        write(folder, "tsconfig.json", CONFIG);
    }
}

fn fixture(name: &str, cargo: bool, vcs: &GitVcs) -> Fixture {
    let tree = temp_tree(&format!("open-stop-resume-{name}"));
    let root = tree.root.join("base");
    if cargo {
        write(&root, "Cargo.toml", CARGO);
        write(&root, "src/lib.rs", "pub fn run() { ghost_one(); ghost_two(); ghost_three(); ghost_four(); }\n");
    } else {
        write(&root, "package.json", "{}");
        write(&root, "packages/a/logger.ts", "export class Logger { info() {} }\n");
        write(&root, "src/use.ts", "import { Logger } from '@project/logger';\nexport function run() { ghostOne(); ghostTwo(); ghostThree(); ghostFour(); const logger = new Logger(); logger.info(); }\n");
    }
    git(&root, &["init", "-q"]);
    write(&root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let base = Store::open_writer(&database_path(&root)).unwrap();
    assert!(index_repo(&root, &base, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let (folder, fresh) = (tree.root.join("layer"), tree.root.join("fresh"));
    add_worktree(&root, &folder, cargo);
    add_worktree(&root, &fresh, cargo);
    Fixture { tree, root, folder, fresh, base: Some(base) }
}

fn reader(fx: &Fixture) -> Box<Store> {
    Box::new(Store::open_reader(&database_path(&fx.root)).unwrap())
}

fn stop_phase(fx: &Fixture, vcs: &GitVcs) -> (Store, Vec<String>) {
    let db = database_path(&fx.folder);
    let cancel = AtomicBool::new(false);
    let (layer, stopped) = catch_up_overlay(&db, reader(fx), vcs, &fx.folder, false,
        &options(vcs), &mut |progress| {
            if progress.phase == IndexPhase::Resolving && progress.current >= 1 && !cancel.load(Ordering::SeqCst) {
                let now = LayeredStore::open_reader(&db, reader(fx)).unwrap().into_store();
                if !answers(&now, true).is_empty() {
                    cancel.store(true, Ordering::SeqCst);
                }
            }
        }, Some(&cancel)).unwrap();
    let stopped = stopped.unwrap();
    assert!(stopped.cancelled && !stopped.success, "{stopped:?}");
    assert_ne!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(layer.counts().unwrap().pending_references > 0, "the stopped job must leave work");
    let failed = answers(&layer, true);
    assert!(!failed.is_empty(), "the stopped job must leave failed references");
    (layer, failed)
}

fn resume_phase(fx: &Fixture, vcs: &GitVcs, settled: Option<&[String]>) -> Store {
    let db = database_path(&fx.folder);
    let mut observed = None;
    let (layer, result) = catch_up_overlay(&db, reader(fx), vcs, &fx.folder, false, &options(vcs),
        &mut |progress| {
            if progress.phase == IndexPhase::Resolving && observed.is_none() {
                let now = LayeredStore::open_reader(&db, reader(fx)).unwrap().into_store();
                observed = Some(answers(&now, true));
            }
        }, None).unwrap();
    assert!(result.is_some_and(|r| r.success && !r.cancelled));
    if let Some(settled) = settled {
        let after_requeue = observed.expect("resume must report resolution");
        for reference in settled {
            assert!(after_requeue.contains(reference), "a settled failure was requeued: {reference}");
        }
    }
    layer
}

fn open_phase(fx: &Fixture, state: &Path) -> Store {
    let root_str = fx.folder.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process(state);
    let reply = wire.request("ensure", json!({"projectPath": root_str}));
    assert_eq!(reply["ok"], true, "{reply}");
    assert!(jobs.wait_ended_ok("open", root_str), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
    let layer = LayeredStore::open_reader(&database_path(&fx.folder), reader(fx)).unwrap().into_store();
    assert_eq!(layer.own_metadata("stop_resume_test_marker").unwrap().as_deref(), Some("kept"));
    layer
}

fn assert_matches_fresh(fx: &Fixture, vcs: &GitVcs, layer: &Store) {
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    let (fresh, result) = catch_up_overlay(&database_path(&fx.fresh), reader(fx), vcs, &fx.fresh, false,
        &options(vcs), &mut |_| {}, None).unwrap();
    assert!(result.is_some_and(|r| r.success && !r.cancelled));
    assert_eq!(fresh.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(answers(layer, false), answers(&fresh, false));
}

#[test]
fn zit_stopped_layer_resumes_without_requeueing_settled_references() {
    let vcs = GitVcs::default();
    for (name, cargo) in [("tsconfig", false), ("cargo", true)] {
        let fx = fixture(&format!("resume-{name}"), cargo, &vcs);
        let (layer, failed) = stop_phase(&fx, &vcs);
        drop(layer);
        let layer = resume_phase(&fx, &vcs, Some(&failed));
        assert_matches_fresh(&fx, &vcs, &layer);
    }
}

#[test]
fn zit_stopped_layer_catches_up_after_base_moves() {
    let vcs = GitVcs::default();
    let fx = fixture("moved", false, &vcs);
    drop(stop_phase(&fx, &vcs));
    write(&fx.root, "extra.ts", "export function extra() {}\n");
    git(&fx.root, &["add", "extra.ts"]);
    git(&fx.root, &["commit", "-q", "-m", "move base"]);
    assert!(index_repo(&fx.root, fx.base.as_ref().unwrap(), &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let layer = resume_phase(&fx, &vcs, None);
    assert_matches_fresh(&fx, &vcs, &layer);
}

#[test]
fn zit_completed_layer_rebuilt_for_a_new_scope_rereads_its_config() {
    let vcs = GitVcs::default();
    let fx = fixture("rebuild", false, &vcs);
    let layer = resume_phase(&fx, &vcs, None);
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(layer.own_metadata(::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY).unwrap().is_some());
    drop(layer);
    write(&fx.folder, ".gitignore", "ignored/\n");
    write(&fx.fresh, ".gitignore", "ignored/\n");
    let layer = resume_phase(&fx, &vcs, None);
    assert_matches_fresh(&fx, &vcs, &layer);
}

#[test]
fn zit_builder_open_keeps_and_finishes_stopped_layer() {
    let vcs = GitVcs::default();
    let mut fx = fixture("open", false, &vcs);
    let state = fx.tree.root.join("state");
    register_project_over(&state, &fx.folder, &RegisterOptions {
        base: Some(fx.root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    let (layer, _) = stop_phase(&fx, &vcs);
    layer.set_metadata("stop_resume_test_marker", "kept", 1).unwrap();
    drop(layer);
    drop(fx.base.take());
    let layer = open_phase(&fx, &state);
    assert_matches_fresh(&fx, &vcs, &layer);
}
