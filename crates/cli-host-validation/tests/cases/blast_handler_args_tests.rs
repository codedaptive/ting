use cli_host_validation::{BlastCliArgs, blast_handler_args};
use serde_json::json;

#[test]
fn zut_supplied_values_are_strings_and_strict_is_true() {
    let args = BlastCliArgs { base: Some("main".into()), depth: Some("2".into()), format: Some("json".into()), path: Some("repo".into()), strict: true, error: None };
    assert_eq!(blast_handler_args(&args), json!({"base": "main", "depth": "2", "format": "json", "strict": true}).as_object().unwrap().clone());
}

#[test]
fn zut_project_path_and_parse_error_never_reach_handler() {
    let args = BlastCliArgs { path: Some("repo".into()), error: Some("oops".into()), ..Default::default() };
    assert_eq!(blast_handler_args(&args), json!({}).as_object().unwrap().clone());
}
