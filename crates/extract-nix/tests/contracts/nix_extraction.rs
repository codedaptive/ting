//! Nix extraction examples from the fork at 4fdda779.

use extract_golden::named;
use super::nix_support::{extract_nix, names};
use ::shared_model::{EdgeKind, NodeKind};

/// Fork __tests__/extraction.test.ts:331-361.
#[test]
fn nix_distinguishes_variable_and_function_bindings() {
    let source = r#"
let
  plainValue = 10;
  simpleFn = arg: arg + 1;
  destructuredFn = { lib, stdenv }: lib.getName stdenv;
  curriedFn = a: b: builtins.toString (a + b);
in
{
  exportedValue = plainValue;
  exportedFn = curriedFn;
}
"#;
    let result = extract_nix("default.nix", source);
    for name in ["plainValue", "exportedValue"] {
        assert!(named(&result, NodeKind::Variable, name).is_some(), "{name}");
    }
    for (name, signature) in [("simpleFn", "(arg)"), ("destructuredFn", "{ lib, stdenv }"), ("curriedFn", "a : b")] {
        assert_eq!(named(&result, NodeKind::Function, name).and_then(|n| n.signature.as_deref()), Some(signature));
    }
    let calls = names(&result, EdgeKind::Calls);
    assert!(calls.contains(&"lib.getName"));
    assert_eq!(calls.iter().filter(|name| **name == "builtins.toString").count(), 1);
}

/// Fork __tests__/extraction.test.ts:363-378.
#[test]
fn nix_extracts_inherited_attributes_as_variables() {
    let source = r#"
let
  inherit lib;
  inherit (pkgs) stdenv writeShellScriptBin;
in
stdenv.mkDerivation {}
"#;
    let result = extract_nix("default.nix", source);
    for name in ["lib", "stdenv", "writeShellScriptBin"] {
        assert!(named(&result, NodeKind::Variable, name).is_some(), "{name}");
    }
}

/// Fork __tests__/extraction.test.ts:380-398.
#[test]
fn nix_emits_only_static_project_path_imports() {
    let source = r#"
let
  local = import ./x.nix;
  defaultFile = builtins.import ./dir;
  packageSet = import <nixpkgs> {};
  fromSources = import sources.nixpkgs {};
  dynamic = import selectedPath;
in
local
"#;
    let result = extract_nix("default.nix", source);
    let imports: Vec<&str> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, ["./x.nix", "./dir"]);
    assert_eq!(names(&result, EdgeKind::Imports), ["./x.nix", "./dir"]);
}

/// Fork __tests__/extraction.test.ts:400-417.
#[test]
fn nix_module_lists_emit_literal_file_imports() {
    let source = r#"
{ config, lib, ... }:
{
  imports = [ ./hardware.nix ../common inputs.foo.nixosModules.bar ];
  home-manager.users.demo.imports = [ ./home.nix ];
  flake.modules = [ ./configuration.nix ];
  notAModuleList = [ ./ignored.nix ];
}
"#;
    let result = extract_nix("configuration.nix", source);
    let imports = names(&result, EdgeKind::Imports);
    assert_eq!(imports, ["./hardware.nix", "../common", "./home.nix", "./configuration.nix"]);
    assert!(!imports.contains(&"inputs.foo.nixosModules.bar"));
}

/// Fork __tests__/extraction.test.ts:419-439.
#[test]
fn nix_call_package_emits_static_imports_and_calls() {
    let source = r#"
{ pkgs, newScope }:
let
  hello = pkgs.callPackage ./pkgs/hello { };
  tools = pkgs.callPackages ../tools/all.nix { };
  dynamic = pkgs.callPackage pkgPath { };
in
{
  inherit hello tools dynamic;
}
"#;
    let result = extract_nix("overlay.nix", source);
    assert_eq!(names(&result, EdgeKind::Imports), ["./pkgs/hello", "../tools/all.nix"]);
    assert!(names(&result, EdgeKind::Calls).contains(&"pkgs.callPackage"));
}

/// Fork __tests__/extraction.test.ts:441-466.
#[test]
fn nix_exports_returned_top_level_members_only() {
    let source = r#"
{ lib, stdenv }:
let
  localValue = 10;
in
{
  exported = localValue;
  package = { name }: stdenv.mkDerivation { inherit name; };
  nested = {
    privateNested = true;
  };
  inherit (lib) licenses;
}
"#;
    let result = extract_nix("default.nix", source);
    for (name, exported) in [("localValue", false), ("exported", true), ("package", true), ("privateNested", false), ("licenses", true)] {
        assert_eq!(result.nodes.iter().find(|n| n.name == name).and_then(|n| n.is_exported), Some(exported), "{name}");
    }
    assert!(named(&result, NodeKind::Function, "package").is_some());
}
