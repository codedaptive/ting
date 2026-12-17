// codechi:test zut
use super::module_config_digest;

#[test]
fn zut_digest_invalid_or_scalar_json_as_empty_text() {
    for text in ["", "not json", "null", "true", "42", r#""text""#] {
        assert_eq!(module_config_digest(text), "e3b0c44298fc1c14", "{text}");
    }
}

#[test]
fn zut_digest_empty_fields_in_objects_and_arrays() {
    for text in ["{}", "[1]", r#"{"compilerOptions":null}"#] {
        assert_eq!(module_config_digest(text), "fe44a8cccd89edae", "{text}");
    }
}

#[test]
fn zut_digest_selected_fields_has_the_specified_sha256_prefix() {
    let text = r#"{"extends":"./base.json","compilerOptions":{"baseUrl":".","paths":{"@a/*":["src/a/*"]}}}"#;
    assert_eq!(module_config_digest(text), "0051c2d1f90c89a8");
}

#[test]
fn zut_digest_ignores_strict_comments_whitespace_and_trailing_commas() {
    let plain = r#"{"extends":"./base.json","compilerOptions":{"baseUrl":".","paths":{"@a/*":["src/a/*"]}}}"#;
    let jsonc = "{ // config\n \"extends\": \"./base.json\", \"compilerOptions\": { \"strict\": true, \"baseUrl\": \".\", \"paths\": { \"@a/*\": [\"src/a/*\",], }, }, }";
    assert_eq!(module_config_digest(plain), module_config_digest(jsonc));
    assert_eq!(module_config_digest(jsonc), "0051c2d1f90c89a8");
}

#[test]
fn zut_digest_preserves_paths_key_order() {
    let first = r#"{"compilerOptions":{"paths":{"@a/*":["a/*"],"@b/*":["b/*"]}}}"#;
    let reversed = r#"{"compilerOptions":{"paths":{"@b/*":["b/*"],"@a/*":["a/*"]}}}"#;
    assert_ne!(module_config_digest(first), module_config_digest(reversed));
}

#[test]
fn zut_digest_changes_when_base_url_or_extends_or_paths_change() {
    let original = r#"{"extends":"a","compilerOptions":{"baseUrl":"src","paths":{"x":["a"]}}}"#;
    for changed in [
        r#"{"extends":"b","compilerOptions":{"baseUrl":"src","paths":{"x":["a"]}}}"#,
        r#"{"extends":"a","compilerOptions":{"baseUrl":"lib","paths":{"x":["a"]}}}"#,
        r#"{"extends":"a","compilerOptions":{"baseUrl":"src","paths":{"x":["b"]}}}"#,
    ] {
        assert_ne!(
            module_config_digest(original),
            module_config_digest(changed)
        );
    }
}

#[test]
fn zut_digest_serializes_integral_numbers_like_javascript() {
    let int = r#"{"compilerOptions":{"paths":{"x":[1]}}}"#;
    let decimal = r#"{"compilerOptions":{"paths":{"x":[1.0]}}}"#;
    assert_eq!(module_config_digest(int), module_config_digest(decimal));
}
