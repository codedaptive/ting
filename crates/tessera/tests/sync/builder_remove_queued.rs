// codechi:test zit
use std::sync::{mpsc, Arc};

use ::builder::{BuilderRequest, BuilderService, JobKind};

use crate::builder_per_repo_runners::hold_cold_builds;
use crate::builder_service_stop::request;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_a_root_whose_build_waits_in_the_queue_is_not_held() {
    let tree = temp_tree("remove-queued");
    let base = tree.root.join("base");
    write(&base, "src/a.rs", "pub fn a() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    git(&base, &["worktree", "add", "-q", "--detach", "../cold", "HEAD"]);
    git(&base, &["worktree", "add", "-q", "--detach", "../layer", "HEAD"]);
    let base = base.to_str().unwrap().to_owned();
    let (send, messages) = mpsc::channel();
    let mut opts = options(&tree.root.join("state"), send, Arc::new(JobLines::default()));
    let env = opts.env.clone();
    opts.env = Arc::new(move |name| if name == "CCTING_LAYER_JOBS" { Some("1".into()) } else { env(name) });
    let (starts, releases) = hold_cold_builds(&mut opts, std::slice::from_ref(&base));
    let service = BuilderService::start(opts).unwrap();
    let releases = releases;
    let ask = |req| request(&service, &messages, req);
    let building = ask(BuilderRequest::Ensure {
        id: 1, project_path: base.clone(), anchor_root: None, folder: None,
    });
    assert_eq!(building["result"]["kind"], "building", "{building}");
    assert_eq!(starts.recv_timeout(EVENT_HANG_GUARD).unwrap(), 0);
    for (name, kind) in [("cold", JobKind::ColdBuild), ("layer", JobKind::Open)] {
        let repo = tree.root.join(name);
        let root = repo.to_str().unwrap().to_owned();
        if kind == JobKind::Open {
            crate::zit_register_no_wait::set_overlay(&tree.root.join("state"), &repo, &base);
        }
        let queued = ask(BuilderRequest::Ensure {
            id: 3, project_path: root.clone(), anchor_root: None, folder: None,
        });
        assert_eq!(queued["ok"], true, "{queued}");
        assert!(service.queue_state().waiting.iter().any(|job| job.root == root && job.kind == kind), "{name}: {queued}");
        let place = ask(BuilderRequest::QueuePlace { id: 4, root: root.clone(), folder: None, ask: false });
        assert_eq!(place["result"]["place"], "queued", "{name}: {place}");
        let answer = ask(BuilderRequest::RemoveIndex { id: 5, root, folder: None });
        assert_eq!(answer["ok"], false, "{name}: {answer}");
        assert_eq!(answer["errorName"], "NotHeldError", "{name}: {answer}");
        assert!(repo.join("src/a.rs").exists(), "{name}");
    }
    releases[0].send(()).unwrap();
    service.stop(EVENT_HANG_GUARD);
    assert_eq!(service.await_teardown(EVENT_HANG_GUARD), Some(3));
}
