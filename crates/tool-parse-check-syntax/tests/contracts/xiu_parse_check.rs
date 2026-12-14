//! Parse-check tool calls over clean and broken source, including a project-mapped extension.

use std::sync::Arc;

use ::root_api::RepoAnchor;
use ::tool_protocol::{Tool, ToolCall};
use ::tool_parse_check_syntax::xiu_parse_check::{parse_check_definition, ParseCheckTool};
use serde_json::{json, Value};

#[test]
fn zit_parse_check_tool() {
    let dir = ::shared::test_support::TempDir::new("parse-check-mapping");
    let root = &dir.path;
    let mut settings = source_memory::MemorySource::default();
    settings.insert(root.join(::source_data::PROJECT_CONFIG_FILENAME), json!({"extensions": {".foo": "typescript"}}).to_string(), 1);
    let tool = ParseCheckTool(settings);
    let projects = Arc::new(project_fake::Table::default());
    assert_eq!(tool.name(), "parse_check");
    assert_eq!(tool.definition(), parse_check_definition());

    let rows = [
        ("clean Rust", "a.rs", "fn main() {}\n", Some(json!({"parses": true}))),
        ("broken Rust", "a.rs", "fn f() { let s = \"é😀\" }\n", Some(json!({"parses": false, "errors": [
            {"line": 1, "col": 22, "message": "missing \";\""}
        ]}))),
        ("clean Python", "a.py", "x = 1\n", Some(json!({"parses": true}))),
        ("broken Python", "a.py", "x = 1\n)\n", Some(json!({"parses": false, "errors": [
            {"line": 2, "col": 0, "message": "syntax error"}
        ]}))),
        (".foo valid TypeScript", "src/a.foo", "export function f(x: number): number { return x + 1; }\n", Some(json!({"parses": true}))),
        (".foo broken TypeScript", "src/b.foo", "export function f(x: number {\n", None),
    ];
    let mut failures = Vec::new();
    for (name, path, content, expected) in rows {
        let args = json!({"projectPath": root, "path": path, "content": content});
        let call = ToolCall {
            project_path: root.clone(),
            focus: Vec::new(),
            args: args.as_object().unwrap().clone(),
            anchor: RepoAnchor { launch_dir: root.clone(), root: root.clone(), common_dir: None },
            projects: projects.clone(),
        };
        match tool.call(&call) {
            Ok(result) if !result.is_error && result.content.len() == 1 && result.content[0].kind == "text" => {
                let actual = serde_json::from_str::<Value>(&result.content[0].text);
                let matches = match (&expected, &actual) {
                    (Some(expected), Ok(actual)) => actual == expected,
                    (None, Ok(actual)) => actual.get("parses") == Some(&json!(false))
                        && actual.get("errors").and_then(Value::as_array).is_some_and(|errors| !errors.is_empty())
                        && actual.get("unsupported").is_none(),
                    _ => false,
                };
                if !matches {
                    failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
                }
            }
            other => failures.push(format!("{name}: expected one successful text item, got {other:?}")),
        }
    }
    assert!(projects.opens.lock().unwrap().is_empty(), "parse check opened a project");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
