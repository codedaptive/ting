// codechi:test zut
use super::test_support::{ref_names, refs, run};
use ::shared::EdgeKind;

/// Fork __tests__/extraction.test.ts:400-417.
#[test]
fn only_literal_static_paths_in_imports_or_modules_lists_count() {
    let source = "{ config, lib, ... }:\n{\n  imports = [ ./hardware.nix ../common inputs.foo.nixosModules.bar \"./s.nix\" ];\n  home-manager.users.demo.imports = [ ./home.nix ];\n  flake.modules = [ ./configuration.nix ];\n  notAModuleList = [ ./ignored.nix ];\n}\n";
    let result = run(source);
    assert_eq!(
        ref_names(&result, EdgeKind::Imports),
        ["./hardware.nix", "../common", "./home.nix", "./configuration.nix"]
    );
}

#[test]
fn each_entry_is_anchored_at_itself() {
    let result = run("{\n  imports = [ ./a.nix ];\n}\n");
    let imports = refs(&result, EdgeKind::Imports);
    assert_eq!((imports[0].line, imports[0].column), (2, 14));
}

#[test]
fn a_non_list_value_emits_nothing() {
    let result = run("{ imports = ./a.nix; }");
    assert!(ref_names(&result, EdgeKind::Imports).is_empty());
}
