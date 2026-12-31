// codechi:test zit
use std::sync::{mpsc, Arc};
use std::time::Duration;

use ::builder::{BuilderRequest, BuilderService, JobKind};
use ::repo_state::{lineage_has_layers, GitVcs};
use ::store::location::registry_file_path;
use serde_json::Value;

use crate::builder_process_support::LIMIT;
use crate::builder_service_support::{options, JobLines};
use crate::support::{git, temp_tree, write};

#[cfg(unix)]
#[test]
fn zit_explicit_init_answers_when_the_graph_registry_cannot_be_read() {
    use std::os::unix::fs::PermissionsExt;
    let tree = temp_tree("explicit-init-unread-graph");
    let base = tree.root.join("base");
    write(&base, "base.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q", "-b", "main"]);
    git(&base, &["config", "ccvcslib.trunk", "main"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    let layer = tree.root.join("layer");
    git(&base, &["worktree", "add", "-q", "-b", "layer", layer.to_str().unwrap()]);
    git(&base, &["config", "branch.layer.ccvcslibparent", "main"]);
    write(&layer, "layer.rs", "pub fn layer() {}\n");
    git(&layer, &["add", "layer.rs"]);
    git(&layer, &["commit", "-q", "-m", "layer"]);
    assert!(lineage_has_layers(&GitVcs::default(), &layer));
    let root = std::fs::canonicalize(&layer).unwrap().to_string_lossy().into_owned();
    let state = tree.root.join("state");
    let (send, _) = mpsc::channel();
    let mut opts = options(&state, send, Arc::new(JobLines::default()));
    let (reply_send, replies) = mpsc::channel();
    opts.send = Arc::new(move |message| {
        let value: Value = serde_json::from_str(&message.to_line()).unwrap();
        if value["id"] == 1 {
            let _ = reply_send.send(value);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    let registry = registry_file_path(&state);
    std::fs::rename(&registry, state.join("unread-graph-registry.db")).unwrap();
    std::fs::create_dir(&registry).unwrap();
    let original_permissions = std::fs::metadata(&state).unwrap().permissions();
    std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o500)).unwrap();

    let (answer, queued) = std::thread::scope(|scope| {
        let init_root = root.clone();
        let service_ref = &service;
        scope.spawn(move || service_ref.handle(BuilderRequest::Init { id: 1, root: init_root, folder: None }));
        let answer = replies.recv_timeout(Duration::from_secs(30));
        let queued = service.queue_state().waiting.iter().any(|job| job.root == root && job.kind == JobKind::ColdBuild);
        std::fs::set_permissions(&state, original_permissions).unwrap();
        service.stop(LIMIT);
        (answer, queued)
    });
    let answer = answer.expect("explicit init did not answer while the graph registry was unreadable");
    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(answer["errorName"], "NotHeldError", "{answer}");
    let diagnostic = answer["error"].as_str().unwrap();
    assert!(diagnostic.contains("could not read the graph registry") && diagnostic.contains("queued"), "{answer}");
    assert!(queued, "the layer's build must remain queued");
}
