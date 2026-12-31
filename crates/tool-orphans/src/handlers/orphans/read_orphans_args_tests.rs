// codechi:test zut
use crate::handlers::orphans::read_orphans_args;
use serde_json::json;

#[test]
fn absent_null_and_empty_base_return_required_guidance_before_format() {
    for args in [json!({"format": 3}), json!({"base": null, "format": 3}), json!({"base": "", "format": 3})] {
        assert_eq!(read_orphans_args(args.as_object().unwrap()).unwrap_err(), "✗ base is required: the git ref to compare against, e.g. \"origin/main\". Orphans lists the symbols added since the merge base of base and HEAD.");
    }
}

#[test]
fn non_string_base_returns_guidance_before_format() {
    for base in [json!(7), json!(false), json!([]), json!({})] {
        let args = json!({"base": base, "format": 7});
        assert_eq!(read_orphans_args(args.as_object().unwrap()).unwrap_err(), "✗ base must be a git ref given as a string, e.g. \"origin/main\".");
    }
}

#[test]
fn non_string_format_returns_guidance() {
    for format in [json!(7), json!(false), json!([]), json!({})] {
        let args = json!({"base": "main", "format": format});
        assert_eq!(read_orphans_args(args.as_object().unwrap()).unwrap_err(), "✗ format must be text or json.");
    }
}

#[test]
fn null_format_is_absent_and_project_path_is_not_checked_here() {
    let args = json!({"base": "main", "format": null, "projectPath": 4});
    let parsed = read_orphans_args(args.as_object().unwrap()).unwrap();
    assert_eq!(parsed.base.as_deref(), Some("main"));
    assert_eq!(parsed.format, None);
}

#[test]
fn any_string_format_is_preserved_for_run_orphans_to_validate() {
    for value in ["text", "json", "markdown", ""] {
        let args = json!({"base": "main", "format": value});
        let parsed = read_orphans_args(args.as_object().unwrap()).unwrap();
        assert_eq!(parsed.base.as_deref(), Some("main"));
        assert_eq!(parsed.format.as_deref(), Some(value));
    }
}
