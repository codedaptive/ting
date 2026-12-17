// codechi:test zit
use super::{blast_cli_args::BlastCliArgs, blast_handler_args::blast_handler_args};
use serde_json::json;

#[test]
fn zut_absent_cli_options_produce_empty_map() {
    assert_eq!(blast_handler_args(&BlastCliArgs::default()), json!({}).as_object().unwrap().clone());
}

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

#[test]
fn zut_each_value_is_independently_optional() {
    let args = BlastCliArgs { depth: Some("all".into()), ..Default::default() };
    assert_eq!(blast_handler_args(&args), json!({"depth": "all"}).as_object().unwrap().clone());
}
