// codechi:test zit
use super::{parse_suspects_args, SuspectsFormat};
use serde_json::{json, Value};

#[test]
fn absent_arguments_use_handler_defaults() {
    let input = json!({});
    let Ok(args) = parse_suspects_args(input.as_object().unwrap()) else {
        panic!("defaults were refused");
    };
    assert_eq!(args.project_path, None);
    assert_eq!(args.limit, Some(25));
    assert_eq!(args.max_edges_per_target, 5);
    assert!(matches!(args.format, SuspectsFormat::Text));
}

#[test]
fn null_arguments_count_as_absent() {
    let input = json!({"projectPath": null, "limit": null, "maxEdgesPerTarget": null, "format": null});
    let Ok(args) = parse_suspects_args(input.as_object().unwrap()) else {
        panic!("null arguments were refused");
    };
    assert_eq!(args.project_path, None);
    assert_eq!(args.limit, Some(25));
    assert_eq!(args.max_edges_per_target, 5);
    assert!(matches!(args.format, SuspectsFormat::Text));
}

#[test]
fn explicit_valid_arguments_are_preserved() {
    let input = json!({"projectPath": "some/project", "limit": "ALL", "maxEdgesPerTarget": "007", "format": "json"});
    let Ok(args) = parse_suspects_args(input.as_object().unwrap()) else {
        panic!("valid arguments were refused");
    };
    assert_eq!(args.project_path.as_deref(), Some("some/project"));
    assert_eq!(args.limit, None);
    assert_eq!(args.max_edges_per_target, 7);
    assert!(matches!(args.format, SuspectsFormat::Json));
}

#[test]
fn explicit_text_format_is_accepted() {
    let input = json!({"format": "text"});
    let Ok(args) = parse_suspects_args(input.as_object().unwrap()) else {
        panic!("text format was refused");
    };
    assert!(matches!(args.format, SuspectsFormat::Text));
}

#[test]
fn non_string_project_path_has_exact_refusal() {
    for value in [json!(1), json!(true), json!([]), json!({})] {
        let input = json!({"projectPath": value});
        assert!(matches!(parse_suspects_args(input.as_object().unwrap()), Err(e) if e == "✗ projectPath must be a string path to the project."));
    }
}

#[test]
fn invalid_limit_has_exact_refusal() {
    let input = json!({"limit": 0});
    assert!(matches!(parse_suspects_args(input.as_object().unwrap()), Err(e) if e == "✗ limit must be a positive integer or \"all\"."));
}

#[test]
fn invalid_edges_has_exact_refusal() {
    let input = json!({"maxEdgesPerTarget": -1});
    assert!(matches!(parse_suspects_args(input.as_object().unwrap()), Err(e) if e == "✗ maxEdgesPerTarget must be a non-negative integer."));
}

#[test]
fn invalid_format_has_exact_refusal() {
    for value in [json!("xml"), json!(1), json!("JSON")] {
        let input = json!({"format": value});
        assert!(matches!(parse_suspects_args(input.as_object().unwrap()), Err(e) if e == "✗ format must be text or json."));
    }
}

#[test]
fn invalid_arguments_are_refused_in_fork_order() {
    for (input, expected) in [
        (json!({"projectPath": 1, "limit": 0, "maxEdgesPerTarget": -1, "format": "xml"}), "✗ projectPath must be a string path to the project."),
        (json!({"limit": 0, "maxEdgesPerTarget": -1, "format": "xml"}), "✗ limit must be a positive integer or \"all\"."),
        (json!({"maxEdgesPerTarget": -1, "format": "xml"}), "✗ maxEdgesPerTarget must be a non-negative integer."),
    ] {
        let map = match &input { Value::Object(map) => map, _ => unreachable!() };
        assert!(matches!(parse_suspects_args(map), Err(e) if e == expected));
    }
}
