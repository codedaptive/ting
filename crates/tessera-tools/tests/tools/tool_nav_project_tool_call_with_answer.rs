use std::sync::Arc;
use serde_json::json;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::Language;
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::test_project::TestProject;
use ::tool_nav::handlers::files::files_definition;
use ::tool_nav::handlers::files::handle_files;
use ::tool_support::registry::project_tool::ProjectTool;

fn rit_the_shared_path_preserves_typed_capture_and_overwrites_wire_focus() {
    let fixture = TestProject::new("captured-project-answer", &[("src/a.rs", Language::Rust, 1)], false);
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: fixture.root().to_path_buf(), focus: vec!["src/inside".into()],
        args: json!({"__cgSessionFocus":["src/forged"]}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: fixture.root().to_path_buf(), root: fixture.root().to_path_buf(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let tool = ProjectTool { name: "files", definition: files_definition, answer: handle_files, worktree_notice: true };
    let mut captured = None;
    let result = tool.call_with_answer(&call, false, |_, args, _| {
        captured = Some(args["__cgSessionFocus"].clone());
        ToolResult::text("captured answer")
    }).unwrap();
    assert_eq!(captured, Some(json!(["src/inside"])));
    assert_eq!(result.content[0].text, "captured answer");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_the_shared_path_preserves_typed_capture_and_overwrites_wire_focus,
    );
}
