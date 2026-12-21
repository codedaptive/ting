// codechi:test zit
use std::path::Path;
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
use crate::support::{git, temp_tree, write};

const CONFIG: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]}}}"#;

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

const CARGO: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

fn add_worktree(base: &Path, folder: &Path, cargo: bool) {
    git(base, &["worktree", "add", "-q", "--detach", folder.to_str().unwrap(), "HEAD"]);
    if cargo {
        write(folder, "Cargo.toml", &format!("{CARGO}\n[dependencies]\nserde = \"1\"\n"));
    } else {
        write(folder, "tsconfig.json", CONFIG);
    }
}

fn run_case(mode: &str) {
    let tree = temp_tree(&format!("open-stop-resume-{mode}"));
    let root = tree.root.join("base");
    let folder = tree.root.join("layer");
    let fresh_folder = tree.root.join("fresh");
    let cargo = mode == "cargo";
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
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: true, resolve_batch: 1, threads: 1, parallel_resolve: false, ..IndexOptions::default() };
    let base = Store::open_writer(&database_path(&root)).unwrap();
    assert!(index_repo(&root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    add_worktree(&root, &folder, cargo);
    add_worktree(&root, &fresh_folder, cargo);
    let state = tree.root.join("state");
    if mode == "open" {
        register_project_over(&state, &folder, &RegisterOptions {
            base: Some(root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
        }, &vcs).unwrap();
    }
    let db = database_path(&folder);
    let cancel = AtomicBool::new(false);
    let (layer, stopped) = catch_up_overlay(&db, Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs, &folder, false, &options, &mut |progress| {
            if progress.phase == IndexPhase::Resolving && progress.current >= 1 {
                cancel.store(true, Ordering::SeqCst);
            }
        }, Some(&cancel)).unwrap();
    let stopped = stopped.unwrap();
    assert!(stopped.cancelled && !stopped.success, "{stopped:?}");
    assert_ne!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    let pending = layer.counts().unwrap().pending_references;
    let failed = answers(&layer, true);
    assert!(pending > 0, "the stopped job must leave work");
    assert!(!failed.is_empty(), "the stopped job must leave failed references");
    if mode == "open" {
        layer.set_metadata("stop_resume_test_marker", "kept", 1).unwrap();
    }
    drop(layer);

    if mode == "moved" {
        write(&root, "extra.ts", "export function extra() {}\n");
        git(&root, &["add", "extra.ts"]);
        git(&root, &["commit", "-q", "-m", "move base"]);
        assert!(index_repo(&root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    }

    let layer = if mode == "open" {
        drop(base);
        let (mut wire, jobs, serving) = in_process(&state);
        let root_str = folder.to_str().unwrap();
        let reply = wire.request("ensure", json!({"projectPath": root_str}));
        assert_eq!(reply["ok"], true, "{reply}");
        assert!(jobs.wait_ended_ok("open", root_str), "{:?}", jobs.all());
        wire.close();
        serving.join().unwrap();
        let layer = LayeredStore::open_reader(&db, Box::new(Store::open_reader(&database_path(&root)).unwrap())).unwrap().into_store();
        assert_eq!(layer.own_metadata("stop_resume_test_marker").unwrap().as_deref(), Some("kept"));
        layer
    } else {
        let mut observed = None;
        let (layer, result) = catch_up_overlay(&db, Box::new(Store::open_reader(base.path()).unwrap()),
            &vcs, &folder, false, &options, &mut |progress| {
                if (mode == "resume" || cargo) && progress.phase == IndexPhase::Resolving && observed.is_none() {
                    let reader = LayeredStore::open_reader(&db, Box::new(Store::open_reader(base.path()).unwrap())).unwrap().into_store();
                    observed = Some(answers(&reader, true));
                }
            }, None).unwrap();
        assert!(result.is_some_and(|r| r.success && !r.cancelled));
        if mode == "resume" || cargo {
            let after_requeue = observed.expect("resume must report resolution");
            for reference in &failed {
                assert!(after_requeue.contains(reference), "a settled failure was requeued: {reference}");
            }
        }
        layer
    };
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    let (fresh, result) = catch_up_overlay(&database_path(&fresh_folder),
        Box::new(Store::open_reader(&database_path(&root)).unwrap()), &vcs, &fresh_folder,
        false, &options, &mut |_| {}, None).unwrap();
    assert!(result.is_some_and(|r| r.success && !r.cancelled));
    assert_eq!(fresh.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(answers(&layer, false), answers(&fresh, false));
}

#[test]
fn zit_stopped_layer_resumes_without_requeueing_settled_references() {
    run_case("resume");
}

#[test]
fn zit_stopped_layer_with_its_own_cargo_toml_does_not_requeue_again() {
    run_case("cargo");
}

#[test]
fn zit_stopped_layer_rebuilt_after_base_moves_rereads_its_config() {
    run_case("moved");
}

#[test]
fn zit_builder_open_keeps_and_finishes_stopped_layer() {
    run_case("open");
}
