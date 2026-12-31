// codechi:test zut
use super::format_function_signature;

fn sig(params: &[&str]) -> String {
    format_function_signature(&params.iter().map(|p| p.to_string()).collect::<Vec<_>>())
}

/// Fork __tests__/extraction.test.ts:331-361 signatures, and nix.ts:114-121's other forms.
#[test]
fn signatures_follow_the_fork() {
    assert_eq!(sig(&["arg"]), "(arg)");
    assert_eq!(sig(&["{ lib, stdenv }"]), "{ lib, stdenv }");
    assert_eq!(sig(&["a", "b"]), "a : b");
    assert_eq!(sig(&["args@x"]), "args@x");
    assert_eq!(sig(&["(x)"]), "(x)");
}

#[test]
fn no_parameter_or_a_blank_one_is_empty_parentheses() {
    assert_eq!(sig(&[]), "()");
    assert_eq!(sig(&[""]), "()");
}
