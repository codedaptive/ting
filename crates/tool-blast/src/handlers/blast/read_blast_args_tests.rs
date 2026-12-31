// codechi:test zut
use super::read_blast_args::read_blast_args;
use serde_json::json;

#[test]
fn numeric_base_returns_guidance() {
    let args = json!({"base": 5});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap_err(), "✗ base must be a git ref given as a string, e.g. \"origin/main\".");
}

#[test]
fn boolean_depth_returns_guidance() {
    let args = json!({"depth": true});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap_err(), "✗ depth must be a positive number or \"all\".");
}

#[test]
fn array_depth_returns_guidance() {
    let args = json!({"depth": [1]});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap_err(), "✗ depth must be a positive number or \"all\".");
}

#[test]
fn object_depth_returns_guidance() {
    let args = json!({"depth": {}});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap_err(), "✗ depth must be a positive number or \"all\".");
}

#[test]
fn numeric_format_returns_guidance() {
    let args = json!({"format": 1});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap_err(), "✗ format must be text, markdown or json.");
}

#[test]
fn string_strict_returns_guidance() {
    let args = json!({"strict": "yes"});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap_err(), "✗ strict must be true or false.");
}

#[test]
fn null_base_is_absent() {
    let args = json!({"base": null});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap().base, None);
}

#[test]
fn null_depth_is_absent() {
    let args = json!({"depth": null});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap().depth, None);
}

#[test]
fn null_format_is_absent() {
    let args = json!({"format": null});
    assert_eq!(read_blast_args(args.as_object().unwrap()).unwrap().format, None);
}

#[test]
fn null_strict_is_false() {
    let args = json!({"strict": null});
    assert!(!read_blast_args(args.as_object().unwrap()).unwrap().strict);
}

#[test]
fn valid_values_pass_through_without_focus() {
    let args = json!({"base": "main", "depth": "3", "format": "json", "strict": true});
    let parsed = read_blast_args(args.as_object().unwrap()).unwrap();
    assert_eq!(parsed.base.as_deref(), Some("main"));
    assert_eq!(parsed.depth, Some(json!("3")));
    assert_eq!(parsed.format.as_deref(), Some("json"));
    assert!(parsed.strict);
    assert!(parsed.focus.is_none());
}
