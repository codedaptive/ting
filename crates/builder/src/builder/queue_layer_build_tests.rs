// codechi:test zut
use super::builder_test_support::idle_shared;
use super::hold_key::HoldKey;
use super::queue_layer_build::queue_layer_build;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::JobKind;
use ::repo_state::git::temp_dir;

#[test]
fn queue_layer_build_requests_one_open_unless_stopping() {
    let base = temp_dir("layer-base");
    for (name, jobs, errors) in [("missing", 1, 0), ("waiting", 1, 0), ("stopping", 0, 1)] {
        let (shared, recorded) = idle_shared(name);
        let root = temp_dir(name);
        let key = HoldKey::of(&root, None);
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some(base.display().to_string()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        if name == "waiting" {
            shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
        }
        shared.lock().stopping = name == "stopping";
        assert!(queue_layer_build(&shared, &root, &key), "{name}");
        let waiting = shared.lock().queue.state().waiting;
        assert_eq!(waiting.len(), jobs, "{name}");
        for job in waiting {
            assert_eq!(job.kind, JobKind::Open);
            assert_eq!(job.root, root.display().to_string());
        }
        assert_eq!(recorded.logs.all().len(), errors, "{name}");
    }
}
