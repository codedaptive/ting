//! A parse check reads the CLI root when one is set, and otherwise picks its root in the server's own data folder.

use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use ::root_api::RepoAnchor;
use ::tool_protocol::{SessionCall, Tool, ToolCall};
use ::shared::test_support::TempDir;

use ::tool_parse_check_syntax::xiu_parse_check::ParseCheckTool;

#[test]
fn zit_parse_check_reads_the_cli_root_or_picks_in_the_servers_folder() {
    assert!(std::env::var_os("CCTING_DIR").is_none(), "run with CCTING_DIR unset: the server's own data folder is read from it");
    let tmp = TempDir::new("parse-check-folder");
    // Only the CLI-selected subdirectory maps .foo to TypeScript.
    let project = tmp.join("project");
    let sub = project.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let mut settings = source_memory::MemorySource::default();
    settings.insert(sub.join(::source_data::PROJECT_CONFIG_FILENAME), json!({"extensions": {".foo": "typescript"}}).to_string(), 1);
    let tool = ParseCheckTool(settings);
    let parses = json!({"parses": true});
    let unsupported = json!({"parses": false, "errors": [], "unsupported": "Ting does not parse this kind of file."});
    let rows: [(&str, Option<&Path>, Value); 2] = [
        ("cli root with a named folder reads the cli root", Some(&sub), parses),
        ("folder alone leaves the fallback root unchanged", None, unsupported),
    ];
    let projects = Arc::new(project_fake::Table::default());
    let mut failures = Vec::new();
    for (row, cli_root, expected) in rows {
        let args = json!({"path": "src/a.foo", "content": "export function f(x: number): number { return x + 1; }\n"});
        let call = ToolCall {
            project_path: project.clone(),
            focus: Vec::new(),
            args: args.as_object().unwrap().clone(),
            anchor: RepoAnchor { launch_dir: project.clone(), root: project.clone(), common_dir: None },
            projects: projects.clone(),
        };
        let slot = Mutex::new(None);
        let allowlist = project_fake::session::Listing::default();
        let session = SessionCall::new(&slot, false, &allowlist).with_cli_folder(Some("cli-data"));
        let session = match cli_root {
            Some(root) => session.with_cli_index_root(root),
            None => session,
        };
        match tool.call_in_session(&call, &session) {
            Ok(result) if serde_json::from_str::<Value>(&result.content[0].text).ok() == Some(expected.clone()) => {}
            other => failures.push(format!("{row}: expected {expected}, got {other:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
