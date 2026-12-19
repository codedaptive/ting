// codechi:test zut
use std::sync::Arc;

use super::builder_test_support::idle_shared_with;
use super::hold_key::HoldKey;
use super::queue_at_session_start::queue_at_session_start_with;
use super::SessionStartQueued::{Copy, Layer, Nothing};
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::JobKind::{Open, Seed};
use ::repo_state::git::temp_dir;
use ::store::location::database_path;

#[test]
fn queue_at_session_start_only_opens_layers_or_seeds_from_siblings() {
    let target = temp_dir("session-target");
    let sibling = temp_dir("session-source");
    let source = sibling.display().to_string();
    let root = target.display().to_string();
    for (name, answer, jobs) in [
        ("overlay", Layer { root: root.clone() }, vec![(Open, vec![])]),
        ("copy", Copy { root: root.clone(), source: source.clone() }, vec![(Seed, vec![source.clone()])]),
        ("cold", Nothing, vec![]),
        ("index-layer", Nothing, vec![]),
        ("building", Nothing, vec![]),
        ("missing", Nothing, vec![]),
        ("disabled", Nothing, vec![]),
        ("stopping", Nothing, vec![]),
        ("indexed", Nothing, vec![]),
    ] {
        let (shared, _recorded) = idle_shared_with(name, |opts| {
            opts.env = Arc::new(move |key| (name == "disabled" && key == "CCTING_NO_AUTO_SEED").then(|| "1".into()));
        });
        if matches!(name, "overlay" | "index-layer") {
            let opts = RegisterOptions {
                kind: Some(if name == "overlay" { ProjectKind::Overlay } else { ProjectKind::Index }),
                base: Some(source.clone()),
                ..Default::default()
            };
            register_project(&shared.options.state_dir, &target, &opts).unwrap();
        }
        if name == "building" {
            shared.lock().building.insert(HoldKey::of(&target, None));
        }
        if name == "indexed" {
            let file = database_path(&target);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, []).unwrap();
        }
        shared.lock().stopping = name == "stopping";
        let path = if name == "missing" { target.join("missing") } else { target.to_path_buf() };
        let actual = queue_at_session_start_with(&shared, &path.to_string_lossy(), None, &|_, _| {
            assert!(!matches!(name, "indexed" | "overlay" | "disabled" | "missing"), "{name}");
            (name != "cold").then(|| (target.to_path_buf(), sibling.to_path_buf()))
        });
        assert_eq!(actual, answer, "{name}");
        let waiting = shared.lock().queue.state().waiting;
        assert_eq!(waiting.len(), jobs.len(), "{name}");
        for (job, expected) in waiting.into_iter().zip(jobs) {
            assert_eq!(job.root, root, "{name}");
            assert_eq!((job.kind, job.also_roots), expected, "{name}");
        }
    }
}
