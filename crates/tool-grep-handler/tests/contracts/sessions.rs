use tool_grep_handler::{grep_definition, GrepTool};
use tool_grep_query::handle_grep;
use ::tool_protocol::Tool;
use tool_support_registry::ProjectTool;
use serde_json::json;

#[test]
fn grep_definition_includes_answer_checkpoint_properties() {
    let tool = GrepTool {
        project: ProjectTool {
            name: "grep",
            definition: grep_definition,
            answer: handle_grep,
            worktree_notice: true,
        },
    };
    let mut expected = grep_definition();
    let properties = expected["inputSchema"]["properties"]
        .as_object_mut()
        .unwrap();
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}));
    assert_eq!(tool.definition(), expected);
}


#[test]
fn bare_call_with_no_index_does_not_open_a_project() {
    use root_api::RepoAnchor;
    use tool_protocol::{ToolCall};
    use std::sync::Arc;
    let dir = shared::test_support::TempDir::new("grep-no-index");
    let root = dir.path.clone();
    let projects = Arc::new(project_fake::Table::default());
    let call = ToolCall {
        project_path: root.clone(),
        focus: vec![],
        args: json!({}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: root.clone(), root: root.clone(), common_dir: None },
        projects: projects.clone(),
    };
    let tool = GrepTool {
        project: ProjectTool {
            name: "grep",
            definition: grep_definition,
            answer: handle_grep,
            worktree_notice: true,
        },
    };
    let result = tool.call(&call).unwrap();
    assert!(result.content[0].text.starts_with(&format!("The project at {} isn't indexed", root.display())));
    assert!(projects.opens.lock().unwrap().is_empty());
}
