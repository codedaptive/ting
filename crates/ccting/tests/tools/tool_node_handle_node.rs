// codechi:test rit
use serde_json::{json, Map, Value};

use ::server_core::protocol::ToolResult;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::TestProject;

use ::tool_node::handlers::node::handle_node::handle_node;

const A: &str = "fn poll() {\n    1\n}\n";
const B: &str = "// b\nfn poll() {\n    2\n}\n";

fn project(label: &str) -> TestProject {
    let nodes = [
        Node {
            end_line: 3,
            ..symbol("a", NodeKind::Function, "poll", "src/a.rs", 1)
        },
        Node {
            end_line: 4,
            ..symbol("b", NodeKind::Function, "poll", "src/b.rs", 2)
        },
    ];
    source_project(label, &[("src/a.rs", A), ("src/b.rs", B)], &nodes, &[])
}

fn call(project: &TestProject, args: Value) -> ToolResult {
    let Value::Object(map) = args else {
        panic!("not an object")
    };
    handle_node(&project.open(), &map, None)
}

fn text(project: &TestProject, args: Value) -> String {
    let result = call(project, args);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

macro_rules! past_offset_test {
    ($name:ident, $offset:expr, $shown:literal) => {
        #[test]
        fn $name() {
            let project = project(stringify!($name));
            assert_eq!(
                text(&project, json!({"file": "src/a.rs", "offset": $offset})),
                concat!("**src/a.rs** has 4 lines — offset ", $shown, " is past the end. no other indexed file depends on it\n\nIndex: no revision write 1")
            );
        }
    };
}

past_offset_test!(rit_node_offset_two_to_53, 9007199254740992.0, "9007199254740992");
past_offset_test!(rit_node_offset_two_to_64, 18446744073709551616.0, "18446744073709552000");
past_offset_test!(rit_node_offset_1e300, 1e300, "1e+300");
past_offset_test!(rit_node_offset_1e21, 1e21, "1e+21");
past_offset_test!(rit_node_offset_fraction_past_end, 9.9, "9");

#[test]
fn rit_node_offset_below_one_reads_from_first_line() {
    let project = project("node-small-offset");
    assert_eq!(text(&project, json!({"file": "src/a.rs", "offset": 0.5})),
        text(&project, json!({"file": "src/a.rs"})));
}

#[test]
fn rit_node_offset_in_range_reads_from_that_line() {
    let project = project("node-normal-offset");
    let result = text(&project, json!({"file": "src/a.rs", "offset": 2}));
    assert!(result.contains("\n\n2\t    1\n3\t}"), "{result}");
    assert!(!result.contains("\n1\t"), "{result}");
}

macro_rules! past_suffix_test {
    ($name:ident, $suffix:literal, $shown:literal) => {
        #[test]
        fn $name() {
            let project = project(stringify!($name));
            assert_eq!(
                text(&project, json!({"file": concat!("src/a.rs:", $suffix)})),
                concat!("**src/a.rs** has 4 lines — offset ", $shown, " is past the end. no other indexed file depends on it\n\nIndex: no revision write 1")
            );
        }
    };
}

past_suffix_test!(rit_node_suffix_rounds_above_two_to_53, "9007199254740993", "9007199254740992");
past_suffix_test!(rit_node_suffix_two_to_64, "18446744073709551616", "18446744073709552000");

#[test]
fn rit_node_suffix_infinite_start_is_ignored() {
    let project = project("node-infinite-suffix");
    assert_eq!(text(&project, json!({"file": format!("src/a.rs:{}", "9".repeat(400))})),
        text(&project, json!({"file": "src/a.rs"})));
}

#[test]
fn rit_a_pinned_definition_is_its_section() {
    // The query of golden node/dispatch-in-file.txt (`node dispatch -f <file>`), in the MCP form.
    let project = project("node-pinned");
    assert_eq!(
        text(&project, json!({"symbol": "poll", "file": "b.rs", "includeCode": true})),
        "**poll** (function)\n\n**Location:** src/b.rs:2\n\n```rust\n2\tfn poll() {\n3\t    2\n4\t}\n```\n\nIndex: no revision write 1"
    );
    assert_eq!(
        text(&project, json!({"symbol": "poll", "line": 1})),
        "**poll** (function)\n\n**Location:** src/a.rs:1\n\nIndex: no revision write 1"
    );
}

#[test]
fn rit_an_ambiguous_name_lists_every_definition() {
    let project = project("node-ambiguous");
    let listed = text(&project, json!({"symbol": "poll"}));
    assert!(
        listed.starts_with("**2 definitions named \"poll\"**\n\nRe-query with `includeCode: true`"),
        "{listed}"
    );
}

#[test]
fn rit_a_file_alone_reads_the_file_and_a_missing_symbol_is_not_found() {
    let project = project("node-file");
    let read = text(&project, json!({"file": "src/a.rs", "symbol": "  "}));
    assert!(read.starts_with("**src/a.rs** — 4 lines, 1 symbol · no other indexed file depends on it\n\n1\tfn poll() {"), "{read}");
    assert_eq!(
        text(&project, json!({"symbol": "zzzqqq"})),
        "No symbol \"zzzqqq\" found in the index\n\nIndex: no revision write 1"
    );
    let refused = handle_node(&project.open(), &Map::new(), None);
    assert!(refused.is_error);
    assert_eq!(
        refused.content[0].text,
        "Error: symbol must be a non-empty string"
    );
}
