use crate::*;

#[test]
fn lambda_values_are_functions_and_other_values_variables() {
    let source = "\nlet\n  plainValue = 10;\n  simpleFn = arg: arg + 1;\n  destructuredFn = { lib, stdenv }: lib.getName stdenv;\n  curriedFn = a: b: builtins.toString (a + b);\nin\n{\n  exportedValue = plainValue;\n  exportedFn = curriedFn;\n}\n";
    let result = run(source);
    let plain = named(&result, NodeKind::Variable, "plainValue").unwrap();
    assert_eq!((plain.signature.as_deref(), plain.is_exported), (Some("= 10"), Some(false)));
    let exported = named(&result, NodeKind::Variable, "exportedValue").unwrap();
    assert_eq!((exported.signature.as_deref(), exported.is_exported), (Some("= plainValue"), Some(true)));
    for (name, signature) in [("simpleFn", "(arg)"), ("destructuredFn", "{ lib, stdenv }"), ("curriedFn", "a : b")] {
        assert_eq!(named(&result, NodeKind::Function, name).unwrap().signature.as_deref(), Some(signature), "{name}");
    }
}

#[test]
fn a_function_body_is_walked_in_the_function_scope() {
    let result = run("{ f = x: g x; v = h 1; }");
    let f = named(&result, NodeKind::Function, "f").unwrap().id.clone();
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
    assert_eq!(named(&result, NodeKind::Variable, "v").unwrap().signature.as_deref(), Some(expected.as_str()));
    let short = format!("{{ v = \"{}\"; }}", "y".repeat(97));
    let result = run(&short);
    let expected = format!("= \"{}\"", "y".repeat(97));
    assert_eq!(named(&result, NodeKind::Variable, "v").unwrap().signature.as_deref(), Some(expected.as_str()));
}

#[test]
fn a_value_of_exactly_a_hundred_units_gets_the_ellipsis() {
    let source = format!("{{ v = \"{}\"; }}", "y".repeat(98));
    let result = run(&source);
    let expected = format!("= \"{}\"...", "y".repeat(98));
    assert_eq!(named(&result, NodeKind::Variable, "v").unwrap().signature.as_deref(), Some(expected.as_str()));
}

#[test]
fn each_inherited_name_is_a_variable() {
    let result = run("\nlet\n  inherit lib;\n  inherit (pkgs) stdenv writeShellScriptBin;\nin\nstdenv.mkDerivation {}\n");
    for name in ["lib", "stdenv", "writeShellScriptBin"] {
        assert_eq!(named(&result, NodeKind::Variable, name).unwrap().is_exported, Some(false), "{name}");
    }
}

#[test]
fn inherited_into_the_returned_set_is_exported_and_the_source_is_walked() {
    let result = run("{ inherit (f x) licenses; }");
    assert_eq!(kinds_and_names(&result), [(NodeKind::Variable, "licenses")]);
    assert_eq!(named(&result, NodeKind::Variable, "licenses").unwrap().is_exported, Some(true));
    assert_eq!(ref_names(&result, EdgeKind::Calls), ["f"]);
}

#[test]
fn a_bare_lambda_declares_nothing_and_walks_only_its_body() {
    let result = run("{ a ? h 1 }: g a");
    assert!(kinds_and_names(&result).is_empty());
    assert_eq!(ref_names(&result, EdgeKind::Calls), ["g"]);
}

#[test]
fn only_the_outer_returned_set_exports_its_members() {
    let result = run("{ lib }:\nlet local = 10; in { nested = { inner = true; }; }");
    for (name, exported) in [("local", false), ("nested", true), ("inner", false)] {
        assert_eq!(named(&result, NodeKind::Variable, name).unwrap().is_exported, Some(exported));
    }
}
