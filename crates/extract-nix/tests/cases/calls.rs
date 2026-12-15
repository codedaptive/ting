use crate::*;

#[test]
fn only_static_project_path_imports_are_emitted() {
    let source = "let\n  local = import ./x.nix;\n  defaultFile = builtins.import ./dir;\n  packageSet = import <nixpkgs> {};\n  fromSources = import sources.nixpkgs {};\n  dynamic = import selectedPath;\nin\nlocal\n";
    let result = run(source);
    assert_eq!(ref_names(&result, EdgeKind::Imports), ["./x.nix", "./dir"]);
    assert!(ref_names(&result, EdgeKind::Calls).is_empty());
}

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

#[test]
fn an_import_node_and_a_file_scoped_reference_at_the_anchor() {
    let result = run("{\n  x = import ./x.nix;\n}\n");
    let import = named(&result, NodeKind::Import, "./x.nix").unwrap();
    assert_eq!(import.signature.as_deref(), Some("import ./x.nix"));
    assert_eq!((import.start_line, import.start_column), (2, 6));
    let imports = refs(&result, EdgeKind::Imports);
    assert_eq!(imports.len(), 1);
    assert_eq!(imports[0].reference_name, "./x.nix");
    assert_eq!(imports[0].from_node_id, result.nodes[0].id);
    assert_eq!((imports[0].line, imports[0].column), (2, 6));
}

#[test]
fn the_signature_is_the_first_hundred_units_of_the_anchor() {
    let source = format!("callPackage ./p.nix {{ k = \"{}\"; }}", "x".repeat(120));
    let result = run(&source);
    let import = named(&result, NodeKind::Import, "./p.nix").unwrap();
    let expected = format!("callPackage ./p.nix {{ k = \"{}", "x".repeat(73));
    assert_eq!(import.signature.as_deref(), Some(expected.as_str()));
}

#[test]
fn only_literal_static_paths_in_imports_or_modules_lists_count() {
    let source = "{ config, lib, ... }:\n{\n  imports = [ ./hardware.nix ../common inputs.foo.nixosModules.bar \"./s.nix\" ];\n  home-manager.users.demo.imports = [ ./home.nix ];\n  flake.modules = [ ./configuration.nix ];\n  notAModuleList = [ ./ignored.nix ];\n}\n";
    let result = run(source);
    assert_eq!(ref_names(&result, EdgeKind::Imports), ["./hardware.nix", "../common", "./home.nix", "./configuration.nix"]);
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
