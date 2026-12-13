use cli_host_validation::{SuspectsCliArgs, suspects_handler_args};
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
