// codechi:test zut
use super::is_synthesized::is_synthesized;

#[test]
fn any_non_null_top_level_value_marks_an_edge_synthesized() {
    for metadata in [
        r#"{"synthesizedBy":"interface-impl"}"#,
        r#"{"synthesizedBy":false}"#,
        r#"{"synthesizedBy":0}"#,
        r#"{"synthesizedBy":{}}"#,
        r#"{"synthesizedBy":[]}"#,
        r#"{"registeredAt":"a.ts:1","synthesizedBy":""}"#,
    ] {
        assert!(is_synthesized(metadata), "{metadata}");
    }
}

#[test]
fn null_missing_nested_or_invalid_metadata_is_not_synthesized() {
    for metadata in [
        r#"{"synthesizedBy":null}"#,
        r#"{"other":{"synthesizedBy":"x"}}"#,
        r#"{"resolved":true}"#,
        r#"[{"synthesizedBy":"x"}]"#,
        r#""synthesizedBy""#,
        "{bad",
        "",
        r#"{"synthesizedBy":"x""#,
        r#"{"synthesizedBy":"#,
        r#"synthesizedBy: x"#,
        r#"{"synthesizedBy":"x",}"#,
        r#"{synthesizedBy:"x"}"#,
    ] {
        assert!(!is_synthesized(metadata), "{metadata}");
    }
}
