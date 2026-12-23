// codechi:test zit

use std::path::Path;
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService, BuilderTimings, QueueClock};
use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use ::repo_state::GitVcs;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
use ::store::{location::{database_path, database_path_in}, IndexCompletion, LayeredStore, Store};

use crate::builder_service_support::{options, JobLines};
use crate::support::{git, temp_tree, write};

#[derive(Default)]
struct OpenClock(OnceLock<Instant>);

impl QueueClock for OpenClock {
    fn now_ms(&self) -> u64 {
        1_000_000 + self.0.get().map_or(0, |start| u64::try_from(start.elapsed().as_millis()).unwrap())
    }
}

struct DeadlineSignal {
    release: mpsc::Sender<()>,
    observed: mpsc::Sender<Instant>,
}

impl FaultLog for DeadlineSignal {
    fn record(&self, fault: &Fault) {
        if fault.reason == FaultReason::JobDeadline {
            let _ = self.observed.send(Instant::now());
            let _ = self.release.send(());
        }
    }
}

#[test]
fn zit_open_job_past_its_deadline_stops_within_the_grace() {
    let tree = temp_tree("open-job-deadline-stop");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "src/base.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let index_options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    for n in 0..20_000 {
        write(&layer, &format!("src/added{n}.rs"), &format!("pub fn added{n}() {{}}\n"));
    }
    write(&layer, "src/base.rs", "pub fn changed() {}\n");
    open_stops_at_deadline(&base, &layer, &state, true);
}

#[test]
fn zit_open_job_stops_at_its_deadline_after_the_parked_rust_requeue_began() {
    let tree = temp_tree("open-job-parked-requeue-deadline");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    let manifest = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    write(&base, "Cargo.toml", manifest);
    for file in 0..4 {
        let source = format!("pub fn caller_{file}() {{\n{}}}\n", "    missing_fixture_call();\n".repeat(10_000));
        write(&base, &format!("src/file_{file}.rs"), &source);
    }
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path_in(&base, None)).unwrap();
    let index_options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    let parked = store.failed_references_with_full_name(&["missing_fixture_call"]).unwrap();
    let parked_total = parked.len();
    assert!(parked_total >= 30_000, "expected at least 30,000 parked calls, got {parked_total}");
    assert!(parked.iter().all(|(reference, _)| reference.language == Some(::shared::Language::Rust)));
    drop(parked);
    store.close().unwrap();
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    write(&layer, "Cargo.toml", &format!("{manifest}\n[dependencies]\nserde = \"1\"\n"));
    open_stops_at_deadline(&base, &layer, &state, false);
}

#[test]
fn zit_open_job_stops_at_its_deadline_inside_a_large_rust_requeue() {
    let tree = temp_tree("open-job-large-requeue-deadline");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    let manifest = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    write(&base, "Cargo.toml", manifest);
    let mut lib = String::new();
    for file in 0..2_000 {
        lib.push_str(&format!("pub mod caller_{file};\n"));
        let callers: String = (0..50)
            .map(|call| format!("pub fn caller_{call}() {{\n    crate::target_{call}();\n}}\n"))
            .collect();
        write(&base, &format!("src/caller_{file}.rs"), &callers);
    }
    lib.extend((0..50).map(|call| format!("pub fn target_{call}() {{}}\n")));
    write(&base, "src/lib.rs", &lib);
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path_in(&base, None)).unwrap();
    let index_options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    let files: Vec<String> = (0..2_000).map(|file| format!("src/caller_{file}.rs")).collect();
    let bound = store.resolution_edges_by_source_files(&files).unwrap().len();
    assert!(bound >= 100_000, "expected at least 100,000 bound calls, got {bound}");
    store.close().unwrap();
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    write(&layer, "Cargo.toml", &format!("{manifest}\n[dependencies]\nserde = \"1\"\n"));
    open_stops_at_deadline(&base, &layer, &state, false);
}

fn open_stops_at_deadline(base: &Path, layer: &Path, state: &Path, gate_until_deadline: bool) {
    let vcs = GitVcs::default();
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    let grace = Duration::from_secs(30);
    opts.timing = BuilderTimings {
        catch_up_deadline: Duration::from_millis(100), deadline_grace: grace, ..opts.timing
    };
    opts.env = Arc::new(|_| None);
    let clock = Arc::new(OpenClock::default());
    opts.clock = clock.clone();
    let (release, gate) = mpsc::channel();
    let (observed, deadline) = mpsc::channel();
    opts.fault_log = Arc::new(DeadlineSignal { release, observed });
    let gate = Mutex::new(gate);
    let watch_options = opts.watch_options.clone();
    let watch_clock = clock.clone();
    opts.watch_options = Arc::new(move || {
        if gate_until_deadline {
            watch_clock.0.get_or_init(Instant::now);
            let _ = gate.lock().unwrap().recv_timeout(Duration::from_secs(10));
        }
        let mut options = watch_options();
        options.watch.probe.env.as_mut().unwrap().insert("CCTING_NO_WATCH".into(), "1".into());
        options
    });
    let root = layer.to_str().unwrap();
    let end_prefix = format!(" job end open {root} ");
    let (ended, end) = mpsc::channel();
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.contains(&end_prefix) {
            let _ = ended.send((Instant::now(), line.to_owned()));
        }
    });
    let service = BuilderService::start(opts).unwrap();
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    if !gate_until_deadline {
        let reader = Store::open_reader(&database_path_in(base, None)).unwrap();
        let overlay = LayeredStore::create(&database_path_in(layer, None), Box::new(reader)).unwrap();
        assert_eq!(overlay.own_metadata(SYNTHESIS_PENDING_KEY).unwrap(), None);
    }
    service.handle(BuilderRequest::Ensure { id: 1, project_path: root.into(), anchor_root: None, folder: None });
    let mut saw_incomplete = gate_until_deadline;
    if !gate_until_deadline {
        let until = Instant::now() + Duration::from_secs(10);
        let mut saw_requeue = false;
        while Instant::now() < until {
            let base_reader = Store::open_reader(&database_path_in(base, None)).unwrap();
            if let Ok(reader) = LayeredStore::open_reader(&database_path_in(layer, None), Box::new(base_reader)) {
                saw_incomplete |= reader.own_completion().ok() == Some(IndexCompletion::Incomplete);
                if reader.own_metadata(SYNTHESIS_PENDING_KEY).ok().flatten().as_deref() == Some("1") {
                    clock.0.get_or_init(Instant::now);
                    saw_requeue = true;
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(saw_requeue, "layer requeue did not begin");
    }
    let stopped = deadline.recv_timeout(Duration::from_secs(10));
    let completed = end.recv_timeout(grace + Duration::from_secs(10));
    let deadline_exit = service.deadline_exit();
    service.stop(Duration::from_secs(30));
    assert!(deadline_exit.is_none(), "{deadline_exit:?}; job lines: {:?}", jobs.all());

    assert!(saw_incomplete, "layer did not begin its index job");
    if !gate_until_deadline {
        let base_reader = Store::open_reader(&database_path_in(base, None)).unwrap();
        let reader = LayeredStore::open_reader(&database_path_in(layer, None), Box::new(base_reader)).unwrap();
        assert_ne!(reader.own_completion().unwrap(), IndexCompletion::Complete);
    }
    let stopped = stopped.expect("open job did not reach its deadline");
    let (finished, line) = completed.expect("open job did not end within its deadline grace");
    assert!(line.contains(&format!(" job end open {root} failed: open job stopped at its deadline of 100 ms (CCTING_CATCH_UP_DEADLINE_MS)")), "{line}");
    assert!(finished.duration_since(stopped) < grace, "open ended {:?} after the deadline stop, grace {grace:?}", finished.duration_since(stopped));
    if !gate_until_deadline {
        let next = open_layer_store(base, layer);
        let fresh = fresh_layer_store(base, layer, state);
        assert_ne!(
            next.own_metadata(MODULE_CONFIG_METADATA_KEY).unwrap(),
            fresh.own_metadata(MODULE_CONFIG_METADATA_KEY).unwrap(),
        );
        let options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
        let result = ::index::overlay::sync_current_overlay(&next, &vcs, layer, None, &options, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(next.own_completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(
            next.own_metadata(MODULE_CONFIG_METADATA_KEY).unwrap(),
            fresh.own_metadata(MODULE_CONFIG_METADATA_KEY).unwrap(),
        );
        assert_eq!(layer_answers(&next), layer_answers(&fresh));
    }
}

fn open_layer_store(base: &Path, layer: &Path) -> Store {
    LayeredStore::open(
        &database_path_in(layer, None),
        Box::new(Store::open_reader(&database_path_in(base, None)).unwrap()),
    )
    .unwrap()
    .into_store()
}

fn fresh_layer_store(base: &Path, layer: &Path, state: &Path) -> Store {
    let fresh_layer = layer.parent().unwrap().join("fresh-layer");
    git(base, &["worktree", "add", "-q", "--detach", fresh_layer.to_str().unwrap(), "HEAD"]);
    write(&fresh_layer, "Cargo.toml", "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nserde = \"1\"\n");
    let fresh_state = state.parent().unwrap().join("fresh-state");
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&fresh_state, send, jobs.clone())).unwrap();
    let vcs = GitVcs::default();
    register_project_over(&fresh_state, &fresh_layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    let root = fresh_layer.to_str().unwrap();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: root.into(), anchor_root: None, folder: None });
    assert!(jobs.wait_ended_ok("open", root), "{:?}", jobs.all());
    service.stop(Duration::from_secs(30));
    open_layer_store(base, &fresh_layer)
}

#[derive(Debug, PartialEq, Eq)]
struct LayerAnswers {
    nodes: usize,
    edges: usize,
    pending: Vec<String>,
    failed: Vec<String>,
    bound: Vec<String>,
}

fn layer_answers(store: &Store) -> LayerAnswers {
    let counts = store.counts().unwrap();
    let mut pending = store
        .pending_references_after(0, 100_000, None)
        .unwrap()
        .into_iter()
        .filter(|reference| reference.language == Some(::shared::Language::Rust))
        .map(reference_key)
        .collect::<Vec<_>>();
    let mut failed = store
        .failed_references_with_full_name(&["missing_fixture_call"])
        .unwrap()
        .into_iter()
        .filter(|(reference, _)| reference.language == Some(::shared::Language::Rust))
        .map(|(reference, _)| reference_key(reference))
        .collect::<Vec<_>>();
    let node_ids = store
        .all_files()
        .unwrap()
        .into_iter()
        .flat_map(|file| store.nodes_by_file(&file.path).unwrap())
        .filter(|node| node.language == ::shared::Language::Rust)
        .map(|node| node.id)
        .collect::<Vec<_>>();
    let ids = node_ids.iter().map(String::as_str).collect::<Vec<_>>();
    let mut bound = store
        .edges_out_of(&ids, &[])
        .unwrap()
        .into_iter()
        .map(|edge| format!("{edge:?}"))
        .collect::<Vec<_>>();
    pending.sort();
    failed.sort();
    bound.sort();
    LayerAnswers { nodes: counts.nodes, edges: counts.edges, pending, failed, bound }
}

fn reference_key(reference: ::shared::UnresolvedReference) -> String {
    format!("{:?}", ::shared::UnresolvedReference { row_id: None, ..reference })
}
