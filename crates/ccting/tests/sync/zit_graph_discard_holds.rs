// codechi:test zit
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use ::builder::{BuilderRequest, BuilderService};
use ::repo_state::GitVcs;
use ::store::location::{database_path, preparing_graph_file_path, search_index_file_path};
use ::store::registry::{JobTarget, Registry};
use ::store::Store;
use serde_json::{json, Value};

use crate::builder_process_support::LIMIT;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_failed_graph_job_discards_its_graph_unless_another_job_holds_it() {
    for other_hold in [true, false] {
        let tree = temp_tree("graph-discard-holds");
        let root = tree.root.join("root");
        write(&root, "root.rs", "pub fn root_marker() {}\n");
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "ccvcslib.trunk", "main"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "root"]);
        let zone = tree.root.join("zone");
        git(&root, &["worktree", "add", "-q", "-b", "zone", zone.to_str().unwrap()]);
        git(&root, &["config", "branch.zone.ccvcslibparent", "main"]);
        write(&zone, "zone.rs", "pub fn zone_marker() {}\n");
        git(&zone, &["add", "zone.rs"]);
        git(&zone, &["commit", "-q", "-m", "zone"]);
        let request = tree.root.join("request");
        git(&zone, &["worktree", "add", "-q", "-b", "request", request.to_str().unwrap(), "zone"]);
        git(&root, &["config", "branch.request.ccvcslibparent", "zone"]);
        write(&request, "request.rs", "pub fn request_marker() {}\n");
        git(&request, &["add", "request.rs"]);
        git(&request, &["commit", "-q", "-m", "request"]);
        let vcs = GitVcs::default();
        let base = Store::open_writer(&database_path(&root)).unwrap();
        let index_options = crate::support::options(&vcs);
        assert!(::index::index_repo(&root, &base, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
        let (_, built) = ::index::overlay::catch_up_overlay(
            &database_path(&zone), &|| Ok(Box::new(Store::open_reader(&database_path(&root)).unwrap())),
            &vcs, &zone, &index_options, &mut |_| {}, None,
        ).unwrap();
        assert!(built.is_some_and(|result| result.success));
        base.close().unwrap();

        let state = tree.root.join("state");
        let (send, messages) = mpsc::channel();
        let jobs = Arc::new(JobLines::default());
        let service = BuilderService::start(options(&state, send, jobs.clone())).unwrap();
        let (entered, at_seal) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let released = Mutex::new(released);
        let first = AtomicBool::new(true);
        service.on_graph_before_seal(Arc::new(move |graph_id: i64, job_id: i64, _: &str| {
            if first.swap(false, Ordering::SeqCst) {
                entered.send((graph_id, job_id)).unwrap();
                released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD).unwrap();
            }
        }));
        service.handle(serde_json::from_value::<BuilderRequest>(json!({
            "id": 1, "op": "ensure", "projectPath": request
        })).unwrap());
        loop {
            let reply: Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
            if reply["id"] == 1 {
                assert_eq!(reply["ok"], true, "{reply}");
                assert_eq!(reply["result"]["kind"], "building");
                break;
            }
        }
        let (graph_id, job_id) = at_seal.recv_timeout(EVENT_HANG_GUARD).unwrap();
        let registry = Registry::open(&state).unwrap();
        let second_job = other_hold.then(|| {
            let target = JobTarget::Branch {
                repository: "other-repository".into(),
                branch: "other-branch".into(),
                commit: "other-commit".into(),
            };
            let id = registry.queue_job(&target, &[]).unwrap();
            registry.hold_graph(id, graph_id).unwrap();
            id
        });
        let preparing = preparing_graph_file_path(&state, graph_id);
        let search = search_index_file_path(&preparing);
        assert!(preparing.is_file() && search.is_file());
        let mut permissions = std::fs::metadata(&search).unwrap().permissions();
        permissions.set_mode(0o400);
        std::fs::set_permissions(&search, permissions).unwrap();
        release.send(()).unwrap();
        assert!(jobs.wait_for(|lines| lines.iter().any(|line|
            (line.contains(" job end prepare-graph ") || line.contains(" job end build-root-graph "))
                && line.contains(" failed: ")
        )), "{:?}", jobs.all());
        let after = registry.read().unwrap();
        assert!(after.jobs.iter().all(|job| job.job_id != job_id), "other_hold={other_hold}");
        assert_eq!(after.graphs.iter().any(|graph| graph.graph_id == graph_id), other_hold, "other_hold={other_hold}");
        assert_eq!(preparing.is_file(), other_hold, "other_hold={other_hold}");
        assert_eq!(search.is_file(), other_hold, "other_hold={other_hold}");
        if let Some(id) = second_job {
            registry.end_job(id).unwrap();
        }
        service.stop(LIMIT);
    }
}
