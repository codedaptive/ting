// codechi:test zut
use super::test_support::{ref_names, run};
use ::shared::EdgeKind;

/// Fork __tests__/extraction.test.ts:419-439.
#[test]
fn call_package_with_a_static_path_is_a_call_and_an_import() {
    let result = run("{ hello = pkgs.callPackage ./pkgs/hello { }; tools = callPackages ../tools/all.nix { }; }");
    assert_eq!(ref_names(&result, EdgeKind::Calls), ["pkgs.callPackage", "callPackages"]);
    assert_eq!(ref_names(&result, EdgeKind::Imports), ["./pkgs/hello", "../tools/all.nix"]);
}

#[test]
fn call_package_with_a_variable_path_is_only_a_call() {
    let result = run("pkgs.callPackage pkgPath { }");
    assert_eq!(ref_names(&result, EdgeKind::Calls), ["pkgs.callPackage"]);
    assert!(ref_names(&result, EdgeKind::Imports).is_empty());
}

#[test]
fn a_lambda_head_makes_no_call() {
    let result = run("(x: x) 1");
    assert!(ref_names(&result, EdgeKind::Calls).is_empty());
}
