use cli_nav_answers::{cli_definition, describe_symbol_node, print_graph_json};
use serde_json::json;

#[test]
fn overloads_keep_the_first_heading_and_all_root_ids_in_input_order() {
    let first = project_fake::node("f1", "run", "function", "rust", "a.rs", 5);
    let mut second = project_fake::node("f2", "run", "function", "rust", "b.rs", 9);
    second.qualified_name.clear();
    assert_eq!(describe_symbol_node(&first), "function Q::run (rust) — a.rs:5");
    assert_eq!(describe_symbol_node(&second), "function run (rust) — b.rs:9");
    let group = cli_definition(&[first, second]);
    assert_eq!(group["definition"]["id"], "f1");
    assert_eq!(group["definition"]["qualifiedName"], "Q::run");
    assert_eq!(group["roots"], json!(["f1", "f2"]));
}

#[test]
fn pretty_json_preserves_structure_escapes_and_javascript_number_spelling() {
    let value = json!({"a\"": [0.0, 1.0, 1e-7, "x\n", null, [], {}]});
    let mut out = Vec::new();
    print_graph_json(&value, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(),
        "{\n  \"a\\\"\": [\n    0,\n    1,\n    1e-7,\n    \"x\\n\",\n    null,\n    [],\n    {}\n  ]\n}\n");
    assert!(print_graph_json(&value, &mut &mut [][..]).is_err());
}
