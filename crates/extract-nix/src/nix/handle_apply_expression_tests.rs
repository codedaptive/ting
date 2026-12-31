// codechi:test zut
use super::test_support::{ref_names, refs, run};
use ::shared::EdgeKind;

/// Fork __tests__/extraction.test.ts:380-398.
#[test]
fn only_static_project_path_imports_are_emitted() {
    let source = "let\n  local = import ./x.nix;\n  defaultFile = builtins.import ./dir;\n  packageSet = import <nixpkgs> {};\n  fromSources = import sources.nixpkgs {};\n  dynamic = import selectedPath;\nin\nlocal\n";
    let result = run(source);
    assert_eq!(ref_names(&result, EdgeKind::Imports), ["./x.nix", "./dir"]);
    assert!(ref_names(&result, EdgeKind::Calls).is_empty());
}

/// Fork __tests__/resolution.test.ts:6099-6119: a curried import reports at its inner apply, once.
#[test]
fn a_curried_import_is_one_import_and_no_call() {
    let result = run("import ./x.nix {}");
    assert_eq!(ref_names(&result, EdgeKind::Imports), ["./x.nix"]);
    assert!(ref_names(&result, EdgeKind::Calls).is_empty());
}

#[test]
fn a_curried_call_reports_once_at_the_outermost_apply_and_arguments_are_walked() {
    let result = run("f (g x) y");
    assert_eq!(ref_names(&result, EdgeKind::Calls), ["f", "g"]);
    let calls = refs(&result, EdgeKind::Calls);
    assert_eq!((calls[0].column, calls[1].column), (0, 3));
}
