// codechi:test zut
use super::function_body_end::function_body_end;

// Fork express.ts:461-467.
#[test]
fn zut_matches_body_after_nested_parameters_and_body() {
    assert_eq!(function_body_end("fn f(a) {x}", 0), Some(10));
    assert_eq!(function_body_end("f(g()){{x}}", 0), Some(10));
}

// Fork express.ts:461-467.
#[test]
fn zut_skips_quoted_braces_and_reports_byte_offset() {
    assert_eq!(function_body_end("f('日本'){'}'}", 0), Some(15));
}

// Fork express.ts:461-467.
#[test]
fn zut_starts_search_at_fn_at() {
    assert_eq!(function_body_end("f(){} g(){x}", 6), Some(11));
}

// Fork express.ts:461-467.
#[test]
fn zut_missing_parameter_or_body_delimiters_return_none() {
    assert_eq!(function_body_end("function f", 0), None);
    assert_eq!(function_body_end("f(a {x}", 0), None);
    assert_eq!(function_body_end("f(a)", 0), None);
    assert_eq!(function_body_end("f(a){x", 0), None);
}
