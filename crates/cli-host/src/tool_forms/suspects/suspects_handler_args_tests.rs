// codechi:test zit
use super::{suspects_cli_args::SuspectsCliArgs, suspects_handler_args::suspects_handler_args};
use serde_json::json;

fn defaults() -> SuspectsCliArgs {
    SuspectsCliArgs { path: None, json: false, limit: None, edges: None, help: false }
}

#[test]
fn zut_defaults_use_cli_limit_edges_and_text() {
    assert_eq!(suspects_handler_args(&defaults()).unwrap(), json!({"limit": 50, "maxEdgesPerTarget": 5, "format": "text"}).as_object().unwrap().clone());
}

#[test]
fn zut_provided_values_remain_strings_and_json_is_selected() {
    let args = SuspectsCliArgs { path: Some("repo".into()), limit: Some("all".into()), edges: Some("0".into()), json: true, help: false };
    assert_eq!(suspects_handler_args(&args).unwrap(), json!({"limit": "all", "maxEdgesPerTarget": "0", "format": "json"}).as_object().unwrap().clone());
}

#[test]
fn zut_invalid_limit_reports_the_raw_value() {
    let args = SuspectsCliArgs { limit: Some("0".into()), ..defaults() };
    assert_eq!(suspects_handler_args(&args), Err("✗ --limit must be a positive integer or \"all\", got \"0\".".into()));
}

#[test]
fn zut_invalid_edges_reports_the_raw_value() {
    let args = SuspectsCliArgs { edges: Some("-1".into()), ..defaults() };
    assert_eq!(suspects_handler_args(&args), Err("✗ --edges must be a non-negative integer, got \"-1\".".into()));
}

#[test]
fn zut_invalid_limit_precedes_invalid_edges() {
    let args = SuspectsCliArgs { limit: Some("x".into()), edges: Some("x".into()), ..defaults() };
    assert_eq!(suspects_handler_args(&args), Err("✗ --limit must be a positive integer or \"all\", got \"x\".".into()));
}
