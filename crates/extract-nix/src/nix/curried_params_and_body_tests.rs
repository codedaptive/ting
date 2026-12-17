// codechi:test rit
use super::curried_params_and_body;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

fn params_and_body_kind(source: &str) -> (Vec<String>, Option<&'static str>) {
    with_first(source, "function_expression", |node| {
        let (params, body) = curried_params_and_body(node, &WalkSource::utf8(source));
        (params, body.map(|b| b.kind()))
    })
}

#[test]
fn curried_lambdas_give_one_parameter_each_and_the_innermost_body() {
    assert_eq!(
        params_and_body_kind("a: b: builtins.toString (a + b)"),
        (vec!["a".to_string(), "b".to_string()], Some("apply_expression"))
    );
}

#[test]
fn a_pattern_parameter_is_kept_as_written_without_its_colon() {
    assert_eq!(
        params_and_body_kind("{ lib, stdenv }: lib.getName stdenv"),
        (vec!["{ lib, stdenv }".to_string()], Some("apply_expression"))
    );
    assert_eq!(
        params_and_body_kind("args@{ x, ... } : x"),
        (vec!["args@{ x, ... }".to_string()], Some("variable_expression"))
    );
}
