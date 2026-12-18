// codechi:test zit

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::repo_state::GitVcs;
use ::store::{location::database_path, Store, StoreError};
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

macro_rules! overlay_request_case {
    ($name:ident, $operation:literal) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let base = tree.root.join("base");
            let layer = tree.root.join("layer");
            let state = tree.root.join("state");
            write(&base, "file.rs", "pub fn base() {}\n");
            git(&base, &["init", "-q"]);
            git(&base, &["add", "."]);
            git(&base, &["commit", "-q", "-m", "fixture"]);
            git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
            let vcs = GitVcs::default();
            let store = Store::open_writer(&database_path(&base)).unwrap();
            let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
            assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
            store.close().unwrap();
            register_project_over(&state, &layer, &RegisterOptions {
                base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
            }, &vcs).unwrap();
            let root = layer.to_str().unwrap();
            let (mut wire, jobs, serving) = in_process(&state);
            assert!(jobs.wait_ended_ok("open", root), "{:?}", jobs.all());
            let answer = wire.request($operation, json!({"root": root, "quiet": false}));
            assert_eq!(answer["ok"], true, "rules 11, 12: {answer}");
            if $operation == "init" {
                assert_eq!(answer["result"]["outcome"], "alreadyInitialized", "rule 40: {answer}");
            } else {
                assert_eq!(answer["result"]["success"], true, "{answer}");
            }
            let error = Store::open_reader(&database_path(&layer)).err();
            assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "rule 11: {error:?}");
            wire.close();
            serving.join().unwrap();
        }
    };
}
overlay_request_case!(zit_init_on_an_overlay_folder_builds_its_layer, "init");
overlay_request_case!(zit_index_on_an_overlay_folder_builds_its_layer, "index");
