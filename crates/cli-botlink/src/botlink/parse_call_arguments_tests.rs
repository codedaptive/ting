// codechi:test zut
use super::parse_call_arguments;
use serde_json::json;

fn parse(tokens: &[&str]) -> Result<serde_json::Value, String> {
    let tokens: Vec<String> = tokens.iter().map(|s| s.to_string()).collect();
    parse_call_arguments(&tokens)
}

#[test]
fn no_tokens_is_an_empty_object() {
    assert_eq!(parse(&[]), Ok(json!({})));
}

#[test]
fn a_positional_json_object_or_args_is_the_base() {
    let nested = r#"{"projectPath":"/r","symbols":["a","b"],"opts":{"depth":2}}"#;
    let want = json!({"projectPath": "/r", "symbols": ["a", "b"], "opts": {"depth": 2}});
    assert_eq!(parse(&[nested]), Ok(want.clone()));
    assert_eq!(parse(&["--args", nested]), Ok(want.clone()));
    assert_eq!(parse(&[&format!("--args={nested}")]), Ok(want));
}

#[test]
fn key_value_pairs_overlay_the_base_and_decode_integers_and_booleans_only() {
    let got = parse(&[
        r#"{"limit":1,"query":"x"}"#,
        "--limit",
        "3",
        "--fresh",
        "true",
        "--ratio",
        "1.5",
        "--name",
        "node",
        "--strict",
    ]);
    assert_eq!(
        got,
        Ok(
            json!({"limit": 3, "query": "x", "fresh": true, "ratio": "1.5", "name": "node", "strict": true})
        )
    );
}

#[test]
fn a_bare_double_dash_is_skipped() {
    assert_eq!(parse(&["--", "--limit", "2"]), Ok(json!({"limit": 2})));
}

#[test]
fn arguments_that_are_not_one_json_object_are_refused() {
    let err = parse(&["[1,2]"]).unwrap_err();
    assert!(err.contains("must be a JSON object"), "{err}");
    let err = parse(&["--args", "{oops"]).unwrap_err();
    assert!(err.contains("must be a JSON object"), "{err}");
    let err = parse(&["{}", "--args", "{}"]).unwrap_err();
    assert!(err.contains("given twice"), "{err}");
    let err = parse(&["--args"]).unwrap_err();
    assert!(err.contains("'--args' needs a JSON object"), "{err}");
}
