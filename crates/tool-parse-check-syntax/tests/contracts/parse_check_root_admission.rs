//! Parse checks admit the root they read, including the no-index fallback.

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::server_core_anchor::anchor::index_root_admission;
use ::tool_protocol::RepoAnchor;
use ::server_core_projects::projects::OpenProjects;
use ::tool_protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::shared::sensitive_path::validate_project_path;
use ::tool_parse_check_syntax::xiu_parse_check::ParseCheckTool;
use ::tool_support::handlers::error_result;
use serde_json::{json, Value};

#[test]
fn zit_parse_check_admits_every_root() {
    let project = ::shared::test_support::TempDir::new("parse-root-project");
    let other = ::shared::test_support::TempDir::new("parse-root-anchor");
    fs::write(project.path.join(::source_files::PROJECT_CONFIG_FILENAME), json!({"extensions": {".foo": "typescript"}}).to_string()).unwrap();
    let projects = Arc::new(OpenProjects::new(Arc::new(|_| Err("project must not be opened".into())), None));
    let anchor = |root: &Path| RepoAnchor {
        launch_dir: root.to_path_buf(),
        root: root.to_path_buf(),
        common_dir: None,
    };
    let rows = [
        ("inside anchor", project.path.as_path(), anchor(&project.path), None),
        (
            "outside anchor",
            project.path.as_path(),
            anchor(&other.path),
            Some(ToolResult::text(index_root_admission(&anchor(&other.path), &project.path).unwrap())),
        ),
        #[cfg(unix)]
        (
            "sensitive project path",
            Path::new("/etc"),
            // A session's anchor root is canonical (/etc is /private/etc on macOS), so admission passes.
            anchor(&fs::canonicalize("/etc").unwrap()),
            Some(error_result(&validate_project_path(Path::new("/etc")).unwrap())),
        ),
    ];
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist);
    let mut failures = Vec::new();
    for (name, root, anchor, expected) in rows {
        let args = json!({
            "projectPath": root,
            "path": "src/a.foo",
            "content": "export function f(x: number): number { return x + 1; }\n"
        });
        let call = ToolCall {
            project_path: root.to_path_buf(),
            focus: Vec::new(),
            args: args.as_object().unwrap().clone(),
            anchor,
            projects: projects.clone(),
        };
        match ParseCheckTool.call_in_session(&call, &session) {
            Ok(actual) => {
                let parsed = actual.content.first().and_then(|item| serde_json::from_str::<Value>(&item.text).ok());
                let matches = match &expected {
                    Some(expected) => actual == *expected && parsed.as_ref().and_then(|v| v.get("parses")).is_none(),
                    None => !actual.is_error
                        && actual.content.len() == 1
                        && actual.content[0].kind == "text"
                        && parsed == Some(json!({"parses": true})),
                };
                if matches {
                    eprintln!("PASS {name}");
                } else {
                    failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
                }
            }
            Err(error) => failures.push(format!("{name}: call failed: {error}")),
        }
    }
    assert!(projects.roots().is_empty(), "parse check opened a project");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
