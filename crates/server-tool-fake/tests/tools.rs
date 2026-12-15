use serde_json::{json, Value};
use server_tool_fake::{echo, FailingTool};
use std::sync::Arc;
use tool_protocol::{contracts, Tool, ToolCall};

fn request() -> ToolCall {
    let root = std::env::current_dir().unwrap();
    ToolCall {
        project_path: root.join("src"),
        focus: vec!["lib".into()],
        args: json!({"query":"abc"}).as_object().unwrap().clone(),
        projects: Arc::new(project_fake::Table::at(&root)),
        anchor: root_api::RepoAnchor { launch_dir: root.clone(), root: root.clone(), common_dir: None },
    }
}

#[test]
fn calls() {
    let call = request();
    let root = &call.anchor.root;
    let tool = echo("read");
    contracts::tool(tool.as_ref());
    contracts::tool(&FailingTool);
    assert_eq!(tool.name(), "read");
    let result = tool.call(&call).unwrap();
    let row: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(row, json!({"projectPath":root.join("src"),"focus":["lib"],"args":{"query":"abc"},"anchorRoot":root}));
    assert_eq!(FailingTool.call(&call).unwrap_err(), "boom");
}

#[test]
fn probes() {
    use server_tool_fake::{ProbeTool, Schema, SessionProbe};
    use std::sync::{atomic::Ordering, Mutex};
    let call = request();
    let schema = Schema("files", json!({"type":"object"}));
    contracts::tool(&schema);
    assert_eq!(schema.definition()["name"], "old");
    assert!(schema.call(&call).is_err());
    let probe = SessionProbe::default();
    contracts::tool(&probe);
    assert!(probe.call(&call).is_err());
    {
        let slot = Mutex::default();
        let listing = project_fake::session::Listing(&["explore"]);
        let ctx = tool_protocol::SessionCall::new(&slot, true, &listing).with_cli_index_root(&call.anchor.root);
        for n in 1..=2 {
            let answer = probe.call_in_session(&call, &ctx).unwrap();
            let row: Value = serde_json::from_str(&answer.content[0].text).unwrap();
            assert_eq!(row["calls"], n);
            assert_eq!(row["cliIndexRoot"], json!(call.anchor.root));
            assert_eq!(row["has_builder"], true);
        }
    }
    assert_eq!(probe.drops.load(Ordering::SeqCst), 1);
    let opening = ProbeTool {
        calls: probe.calls.clone(), before_open: Box::new(|| ()),
        open_root: Some(call.anchor.root.clone()), text: "ran",
    };
    contracts::tool(&opening);
    assert_eq!(opening.call(&call).unwrap().content[0].text, "ran");
    assert_eq!(probe.calls.load(Ordering::SeqCst), 3);
}

#[test]
fn commands() {
    use server_tool_fake::{RequestProbe, UncoveredAt};
    use tool_protocol::{CliCommand, CliCommandCall};
    let request = request();
    let root = &request.anchor.root;
    let gate = UncoveredAt(root.clone(), Some("named"));
    contracts::cli_index_gate(&gate, request.projects.as_ref(), root, &[
        ("explore", root, Some("named"), true), ("node", root, Some("named"), false),
        ("explore", root, None, false), ("explore", &root.join("other"), Some("named"), false),
    ]);
    let command = serde_json::from_value(json!({"command":"files","args":[],"start":root,"launchDir":root})).unwrap();
    let call = CliCommandCall {
        request: &command, index_root: root.clone(), projects: request.projects.clone(), fresh_sync: None,
    };
    for label in [None, Some("label")] {
        let probe = RequestProbe(label);
        contracts::cli_command(&probe, &command, false, None);
        let answer = probe.answer(&call);
        assert_eq!(answer.stderr, "fresh sync: false\n");
        assert_eq!(answer.stdout, label.map(str::to_owned).unwrap_or_else(|| format!("files [] {}\n", root.display())));
    }
}
