use serde_json::{json, Map, Value};

use ::tool_protocol::ToolResult;
use ::shared_model::Language;
use ::shared::PROGRAM_NAME;
use ::tool_support_project::test_project::TestProject;

use ::tool_nav_files::files::handle_files::handle_files;

fn call(project: &TestProject, args: Value) -> ToolResult {
    let Value::Object(map) = args else {
        panic!("not an object")
    };
    handle_files(&project.open(), &map, None)
}

fn text(result: &ToolResult) -> &str {
    assert!(!result.is_error);
    &result.content[0].text
}

fn project(label: &str) -> TestProject {
    let files = [
        ("src/a.rs", Language::Rust, 2),
        ("src/lib/b.rs", Language::Rust, 3),
        ("srcx/c.py", Language::Python, 1),
        ("tests/a_test.rs", Language::Rust, 1),
    ];
    TestProject::new(label, &files, false)
}

fn rit_the_path_filter_is_a_directory_in_any_spelling() {
    let project = project("files-filter");
    for path in ["src", "./src/", "/src", "src\\"] {
        let result = call(&project, json!({"path": path, "format": "flat"}));
        assert_eq!(
            text(&result),
            "**Files (2)**\n\n- src/a.rs (rust, 2 symbols)\n- src/lib/b.rs (rust, 3 symbols)\n\nIndex: no revision write 1",
            "{path}"
        );
    }
    let all = call(&project, json!({"path": ".", "format": "flat"}));
    assert!(text(&all).starts_with("**Files (4)**"));
    let one = call(&project, json!({"path": "src/a.rs", "format": "flat"}));
    assert!(text(&one).starts_with("**Files (1)**"));
}

fn rit_the_pattern_narrows_and_nothing_left_has_its_answer() {
    let project = project("files-pattern");
    let tests = call(
        &project,
        json!({"pattern": "**/*_test.rs", "format": "flat", "includeMetadata": false}),
    );
    assert_eq!(text(&tests), "**Files (1)**\n\n- tests/a_test.rs\n\nIndex: no revision write 1");
    let none = call(&project, json!({"path": "docs"}));
    assert_eq!(text(&none), "No files found matching the criteria.\n\nIndex: no revision write 1");
}

fn rit_the_default_is_the_tree_and_grouped_groups() {
    let project = project("files-formats");
    let tree = call(&project, json!({}));
    assert!(text(&tree).starts_with("**Project Structure (4 files)**\n\n├── src\n│   ├── lib\n"));
    let grouped = call(&project, json!({"format": "grouped"}));
    assert!(text(&grouped).starts_with("**Files by Language (4 total)**\n\n**rust (3)**\n"));
}

fn rit_an_empty_index_says_to_index_first() {
    let project = TestProject::new("files-empty", &[], false);
    let result = handle_files(&project.open(), &Map::new(), None);
    assert_eq!(
        text(&result),
        format!("No files indexed. Run `{PROGRAM_NAME} index` first.\n\nIndex: no revision write 1")
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_the_path_filter_is_a_directory_in_any_spelling,
        rit_the_pattern_narrows_and_nothing_left_has_its_answer,
        rit_the_default_is_the_tree_and_grouped_groups,
        rit_an_empty_index_says_to_index_first,
    );
}
