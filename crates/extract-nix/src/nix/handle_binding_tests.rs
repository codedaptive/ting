// codechi:test zut
use super::test_support::{named, refs, run};
use ::shared::{EdgeKind, NodeKind};

/// Fork __tests__/extraction.test.ts:331-361.
#[test]
fn lambda_values_are_functions_and_other_values_variables() {
    let source = "\nlet\n  plainValue = 10;\n  simpleFn = arg: arg + 1;\n  destructuredFn = { lib, stdenv }: lib.getName stdenv;\n  curriedFn = a: b: builtins.toString (a + b);\nin\n{\n  exportedValue = plainValue;\n  exportedFn = curriedFn;\n}\n";
    let result = run(source);
    let plain = named(&result, NodeKind::Variable, "plainValue");
    assert_eq!((plain.signature.as_deref(), plain.is_exported), (Some("= 10"), Some(false)));
    let exported = named(&result, NodeKind::Variable, "exportedValue");
    assert_eq!((exported.signature.as_deref(), exported.is_exported), (Some("= plainValue"), Some(true)));
    for (name, signature) in [("simpleFn", "(arg)"), ("destructuredFn", "{ lib, stdenv }"), ("curriedFn", "a : b")] {
        assert_eq!(named(&result, NodeKind::Function, name).signature.as_deref(), Some(signature), "{name}");
    }
}

#[test]
fn a_function_body_is_walked_in_the_function_scope() {
    let result = run("{ f = x: g x; v = h 1; }");
    let f = named(&result, NodeKind::Function, "f").id.clone();
    let calls = refs(&result, EdgeKind::Calls);
    assert_eq!(calls.len(), 2);
    assert_eq!((calls[0].reference_name.as_str(), &calls[0].from_node_id), ("g", &f));
    assert_eq!((calls[1].reference_name.as_str(), &calls[1].from_node_id), ("h", &result.nodes[0].id));
}

#[test]
fn a_value_of_a_hundred_units_or_more_is_cut_with_an_ellipsis() {
    let long = format!("{{ v = \"{}\"; }}", "y".repeat(120));
    let result = run(&long);
    let expected = format!("= \"{}...", "y".repeat(99));
    assert_eq!(named(&result, NodeKind::Variable, "v").signature.as_deref(), Some(expected.as_str()));
    let short = format!("{{ v = \"{}\"; }}", "y".repeat(97));
    let result = run(&short);
    let expected = format!("= \"{}\"", "y".repeat(97));
    assert_eq!(named(&result, NodeKind::Variable, "v").signature.as_deref(), Some(expected.as_str()));
}

/// nix.ts `initValue.length >= 100`: a value of exactly 100 units (98 y's and the two quotes) is kept whole and still
/// gets the ellipsis.
#[test]
fn a_value_of_exactly_a_hundred_units_gets_the_ellipsis() {
    let source = format!("{{ v = \"{}\"; }}", "y".repeat(98));
    let result = run(&source);
    let expected = format!("= \"{}\"...", "y".repeat(98));
    assert_eq!(named(&result, NodeKind::Variable, "v").signature.as_deref(), Some(expected.as_str()));
}
