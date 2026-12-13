use super::fixture::assert_no_data_dir_env;
use super::writer::{build_json, reply, session, FakeBuilder};
use serde_json::json;
use project_fake::open_fake_project;
use server_core::projects::OpenProjects;
use server_core_tools::protocol::ToolRegistry;
use server_host_session::{engine::Engine, protocol::Session};
use std::path::PathBuf;
use std::sync::Arc;
use watch_sync::WatchSyncError;

#[test]
fn init_index_and_uninit_route_to_their_builder_method_with_folder_and_quiet_and_reply_with_its_answer() {
    let held = || Some(WatchSyncError::LockUnavailable("held".into()));
    let some = |folder: &str| Some(folder.to_string());
    let rows = [
        (
            "init in a folder",
            json!({"root":"/r","op":"init","folder":".cg"}),
            None,
            json!({"result":{"routed":true,"result":{"outcome":"alreadyInitialized","root":"/r"}}}),
            vec![("init", some(".cg"), false)],
        ),
        (
            "quiet index in a folder",
            json!({"root":"/r","op":"index","folder":".cg","quiet":true}),
            None,
            json!({"result":{"routed":true,"result":build_json()}}),
            vec![("index", some(".cg"), true)],
        ),
        (
            "index, no folder, not quiet",
            json!({"root":"/r","op":"index"}),
            None,
            json!({"result":{"routed":true,"result":build_json()}}),
            vec![("index", None, false)],
        ),
        (
            "uninit in a folder",
            json!({"root":"/r","op":"uninit","folder":".cg"}),
            None,
            json!({"result":{"routed":true,"result":{"removed":true}}}),
            vec![("remove_index", some(".cg"), false)],
        ),
        (
            "uninit, null folder",
            json!({"root":"/r","op":"uninit","folder":null}),
            None,
            json!({"result":{"routed":true,"result":{"removed":true}}}),
            vec![("remove_index", None, false)],
        ),
        (
            "uninit contention",
            json!({"root":"/r","op":"uninit"}),
            held(),
            json!({"error":{"code":-32603,"message":"held","data":{"errorName":"LockUnavailableError"}}}),
            vec![("remove_index", None, false)],
        ),
        (
            "non-string folder",
            json!({"root":"/r","op":"index","folder":5}),
            None,
            json!({"error":{"code":-32602,"message":"Invalid folder"}}),
            vec![],
        ),
    ];
    for (case, params, write_error, expected, asked) in rows {
        let builder = Arc::new(FakeBuilder { write_error, ..Default::default() });
        let answer = reply(&session(Some(builder.clone())), params);
        let key = if expected.get("error").is_some() { "error" } else { "result" };
        assert_eq!(json!({key: answer[key]}), expected, "{case}");
        let asked: Vec<_> = asked
            .into_iter()
            .map(|(method, folder, quiet)| (method, PathBuf::from("/r"), folder, quiet))
            .collect();
        assert_eq!(*builder.writes.lock().unwrap(), asked, "{case}");
    }
}

#[test]
fn index_and_uninit_open_none_of_the_root_until_the_builder_answers() {
    for op in ["index", "uninit"] {
        let builder = Arc::new(FakeBuilder::default());
        let engine = Arc::new(
            Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
                .with_builder(builder.clone()),
        );
        assert!(builder.projects.set(engine.projects.clone()).is_ok());
        let session = Session::shared(None, &[], engine).with_control_client(true);
        assert!(reply(&session, json!({"root":"/r","op":op})).get("result").is_some(), "{op}");
        builder.probe.lock().unwrap().take().unwrap().join().unwrap();
        assert_eq!(*builder.events.lock().unwrap(), ["builder answered", "opened"], "{op}");
    }
}

#[test]
fn sync_and_seed_ask_the_builder_in_the_requests_folder() {
    assert_no_data_dir_env();
    let some = |folder: &str| Some(folder.to_string());
    // (case, params, the folder-form call asked)
    let rows = [
        ("sync in .custom", json!({"root":"/r","op":"sync","folder":".custom"}), ("sync_in", some(".custom"))),
        ("seed in .custom", json!({"root":"/r","op":"seed","folder":".custom"}), ("seed_in", some(".custom"))),
        ("sync, no folder", json!({"root":"/r","op":"sync"}), ("sync_in", None)),
        ("seed, no folder", json!({"root":"/r","op":"seed"}), ("seed_in", None)),
    ];
    for (case, params, (method, folder)) in rows {
        assert_eq!(
            reply(&session(None), params.clone())["result"],
            json!({"routed":false,"reason":"the server has no index builder"}),
            "{case}"
        );
        let builder = Arc::new(FakeBuilder { answer: Some(Ok(None)), ..Default::default() });
        reply(&session(Some(builder.clone())), params);
        assert_eq!(*builder.asked_in.lock().unwrap(), [(method, PathBuf::from("/r"), folder)], "{case}");
    }
}
