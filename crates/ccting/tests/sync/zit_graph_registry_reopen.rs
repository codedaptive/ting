use std::sync::{mpsc, Arc};
use std::time::Duration;

use ::builder::{BuilderRequest, BuilderService};
use ::store::location::registry_file_path;
use ::store::registry::{Registry, StoreState};
use ::store::NodeReads;
use serde_json::Value;

use crate::builder_process_support::LIMIT;
use crate::builder_service_support::{options, JobLines};
use crate::support::{git, temp_tree, write};

macro_rules! rows {
    ($($name:ident: $replace:expr),* $(,)?) => {$ (
        mod $name {
            use super::*;

            #[test]
            fn folder_open_recovers_registry_without_restarting_builder() {
                let tree = temp_tree(stringify!($name));
                let base = tree.root.join("base");
                write(&base, "base.rs", "pub fn base_marker() {}\n");
                git(&base, &["init", "-q", "-b", "main"]);
                git(&base, &["config", "ccvcslib.trunk", "main"]);
                git(&base, &["add", "."]);
                git(&base, &["commit", "-q", "-m", "base"]);
                let commit = git(&base, &["rev-parse", "HEAD"]);
                let layer = tree.root.join("layer");
                git(&base, &["worktree", "add", "-q", "-b", "layer", layer.to_str().unwrap()]);
                git(&base, &["config", "branch.layer.ccvcslibparent", "main"]);
                write(&layer, "layer.rs", "pub fn layer_marker() {}\n");
                git(&layer, &["add", "layer.rs"]);
                git(&layer, &["commit", "-q", "-m", "layer"]);
                let state = tree.root.join("state");
                let (send, replies) = mpsc::channel();
                let service = BuilderService::start(options(&state, send, Arc::new(JobLines::default()))).unwrap();
                let registry = registry_file_path(&state);
                std::fs::rename(&registry, state.join("original.db")).unwrap();
                for suffix in ["-wal", "-shm"] {
                    let mut sidecar = registry.as_os_str().to_os_string();
                    sidecar.push(suffix);
                    match std::fs::rename(sidecar, state.join(format!("original.db{suffix}"))) {
                        Ok(()) => (),
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                        Err(error) => panic!("failed to move registry sidecar {suffix}: {error}"),
                    }
                }
                if $replace {
                    let replacement = tree.root.join("replacement");
                    drop(Registry::open_rebuilding(&replacement, 12345).unwrap());
                    std::fs::rename(registry_file_path(&replacement), &registry).unwrap();
                }
                let root = std::fs::canonicalize(&layer).unwrap().to_string_lossy().into_owned();
                let answer = std::thread::scope(|scope| {
                    let service_ref = &service;
                    scope.spawn(move || service_ref.handle(BuilderRequest::Init { id: 1, root, folder: None }));
                    let answer = loop {
                        let line = replies.recv_timeout(Duration::from_secs(120)).unwrap();
                        let value: Value = serde_json::from_str(&line).unwrap();
                        if value["id"] == 1 { break value; }
                    };
                    service.stop(LIMIT);
                    answer
                });
                assert_eq!(answer["ok"], true, "{answer}");
                let registry = Registry::open(&state).unwrap().read().unwrap();
                assert!(registry.graphs.iter().any(|graph| graph.commit == commit && graph.state == StoreState::Published));
                if $replace {
                    assert_eq!(registry.rebuilt_at, Some(12345));
                } else {
                    assert!(registry.rebuilt_at.is_some());
                }
                let view = ::builder::open_own_layer(&state, &layer, None).unwrap().unwrap();
                assert!(view.nodes_by_name("base_marker").unwrap().iter().any(|node| node.name == "base_marker"));
            }
        }
    )*};
}

rows!(valid_replacement: true, missing_registry: false);
