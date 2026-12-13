use super::*;

fn the_working_directory_anchors_the_session_and_the_focus_reaches_the_tool() {
    let _slot = process_slot(false);
    let r = Repo::new("cwd");
    let init = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}});
    let (code, replies, err) = serve(
        &["--mcp", "--focus", "src/", "--focus=lib", "--focus", "src"],
        &r.repo().join("src"),
        &[init, call(1, "app"), call(2, "/")],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        replies[0]["result"]["serverInfo"]["name"],
        json!("ccting")
    );
    let echoed: Value = serde_json::from_str(&text(&replies[1])).unwrap();
    assert_eq!(
        echoed,
        json!({"projectPath": r.repo().join("src/app"), "focus": ["src", "lib"]})
    );
    assert!(
        text(&replies[2]).contains(&format!("launched in, {},", r.repo().display())),
        "{}",
        text(&replies[2])
    );
}

fn the_path_option_overrides_the_working_directory_as_the_launch_directory() {
    let _slot = process_slot(false);
    let r = Repo::new("path");
    let elsewhere = std::env::temp_dir();
    let (code, replies, _) = serve(
        &["--mcp", "-p", r.repo().to_str().unwrap()],
        &elsewhere,
        &[call(1, "src")],
    );
    assert_eq!(code, 0);
    let echoed: Value = serde_json::from_str(&text(&replies[0])).unwrap();
    assert_eq!(echoed["projectPath"], json!(r.repo().join("src")));
    assert_eq!(echoed["focus"], json!([]));
}

fn a_whole_repository_focus_is_no_focus_and_too_many_focus_values_are_refused() {
    let _slot = process_slot(false);
    let r = Repo::new("focus");
    let (_, replies, _) = serve(
        &["--mcp", "--focus", "src", "--focus", "."],
        &r.repo(),
        &[call(1, "src")],
    );
    let echoed: Value = serde_json::from_str(&text(&replies[0])).unwrap();
    assert_eq!(echoed["focus"], json!([]));
    let mut many = vec!["--mcp"];
    for _ in 0..65 {
        many.extend(["--focus", "src"]);
    }
    let (code, replies, err) = serve(&many, &r.repo(), &[call(1, "src")]);
    assert_eq!(code, 1);
    assert!(replies.is_empty());
    assert_eq!(
        err,
        format!(
            "{} --focus was given 65 times; at most 64 are allowed\n",
            glyphs_for_terminal().err
        )
    );
}

fn the_processs_tool_allowlist_decides_the_listing_and_refuses_what_it_leaves_out() {
    let _slot = process_slot(false);
    let r = Repo::new("tools");
    let list = json!({"jsonrpc": "2.0", "id": 0, "method": "tools/list"});
    let path = r.repo();
    let path = path.to_str().unwrap();
    let (_, replies, _) = serve_with_tools(&["--mcp"], &r.repo(), None, &[list.clone()]);
    assert_eq!(
        replies[0]["result"]["tools"][0]["name"],
        json!("explore")
    );
    let (code, replies, err) =
        serve_with_tools(&["--mcp"], &r.repo(), Some("node"), &[list, call(1, path)]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(replies[0]["result"]["tools"], json!([]));
    assert_eq!(
        replies[1]["result"],
        json!({"content": [{"type": "text", "text": "Error: Tool explore is not enabled for this session (CCTING_MCP_TOOLS)"}], "isError": true})
    );
}

fn zit_no_daemon_set_even_empty_is_ignored_with_one_line_and_the_session_goes_through_the_server() {
    let _slot = process_slot(false);
    let repo = Repo::new("ignored-no-daemon");
    for value in ["", "1"] {
        let (code, replies, err) = serve_case(&["--mcp"], &repo.repo(), None, Some(value), &[call(1, ".")], false);
        assert_eq!(code, 0, "{err}");
        let echoed: Value = serde_json::from_str(&text(&replies[0])).unwrap();
        assert_eq!(echoed["projectPath"], json!(repo.repo()));
        assert_eq!(err, "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.\n", "value {value:?}");
    }
}

fn zit_with_no_server_each_call_is_answered_with_why_and_no_index_is_opened() {
    let _slot = process_slot(false);
    let repo = Repo::new("offline-no-index");
    let requests = [
        json!({"jsonrpc":"2.0", "id":0, "method":"initialize", "params":{}}),
        json!({"jsonrpc":"2.0", "id":1, "method":"tools/list"}),
        call(2, "."),
        json!({"jsonrpc":"2.0", "id":3, "method":"ping"}),
    ];
    let (code, replies, err) = serve_case(&["--mcp"], &repo.repo(), None, None, &requests, true);
    assert_eq!(code, 0, "{err}");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "ccting");
    assert_eq!(replies[1]["result"]["tools"][0]["name"], "explore");
    assert_eq!(replies[2]["error"]["code"], -32603);
    assert!(replies[2]["error"]["message"].as_str().unwrap().starts_with("cannot reach or start the Ting server: "));
    assert_eq!(replies[3]["result"], json!({}));
    assert!(!repo.repo().join(::store::location::DEFAULT_INDEX_DIR).exists());
}

#[test]
fn launch_options_and_session_scope() {
    check_cases![
        the_working_directory_anchors_the_session_and_the_focus_reaches_the_tool,
        the_path_option_overrides_the_working_directory_as_the_launch_directory,
        a_whole_repository_focus_is_no_focus_and_too_many_focus_values_are_refused,
        the_processs_tool_allowlist_decides_the_listing_and_refuses_what_it_leaves_out,
        zit_no_daemon_set_even_empty_is_ignored_with_one_line_and_the_session_goes_through_the_server,
        zit_with_no_server_each_call_is_answered_with_why_and_no_index_is_opened,
    ];
}
