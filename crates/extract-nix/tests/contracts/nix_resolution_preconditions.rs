//! Extraction preconditions, not resolved edges, from the fork at 4fdda779.

use extract_golden::named;
use super::nix_support::{extract_nix, names};
use ::shared_model::{EdgeKind, NodeKind, ReferenceKind};

/// Fork __tests__/resolution.test.ts:6078-6097; languages/nix.ts static import rules.
#[test]
fn nix_relative_import_precondition() {
    let source = "let\n  ports = import ../core/ports.nix;\nin\n{\n  port = ports.https;\n}\n";
    let result = extract_nix("data/postgresql.nix", source);
    assert_eq!(names(&result, EdgeKind::Imports), ["../core/ports.nix"]);
}

/// Fork __tests__/resolution.test.ts:6099-6119; languages/nix.ts apply-expression deduplication.
#[test]
fn nix_directory_and_curried_import_preconditions() {
    let source = "let\n  dir = import ./dir;\n  x = import ./x.nix {};\nin\n{\n  inherit dir x;\n}\n";
    let result = extract_nix("main.nix", source);
    assert_eq!(names(&result, EdgeKind::Imports), ["./dir", "./x.nix"]);
}

/// Fork __tests__/resolution.test.ts:6121-6149; languages/nix.ts module-list and callPackage rules.
#[test]
fn nix_module_list_and_call_package_preconditions() {
    let source = "{ config, pkgs, ... }:\n{\n  imports = [ ./modules/users.nix ./common ];\n  environment.systemPackages = [ (pkgs.callPackage ./pkgs/hello { }) ];\n}\n";
    let result = extract_nix("configuration.nix", source);
    assert_eq!(names(&result, EdgeKind::Imports), ["./modules/users.nix", "./common", "./pkgs/hello"]);
}

/// Fork __tests__/resolution.test.ts:6234-6254; languages/nix.ts static path rules.
#[test]
fn nix_dynamic_imports_have_no_project_import_preconditions() {
    let source = "let\n  pkgs = import <nixpkgs> {};\n  fromSources = import sources.nixpkgs {};\n  dynamic = import selectedPath;\nin\n{\n  inherit pkgs fromSources dynamic;\n}\n";
    let result = extract_nix("main.nix", source);
    assert!(names(&result, EdgeKind::Imports).is_empty());
}

/// Fork __tests__/sync-import-retry.test.ts:157-163; languages/nix.ts static import rules.
#[test]
fn nix_retry_import_preconditions() {
    let source = "{ pkgs }:\nlet\n  foo = import ./foo.nix;\n  bar = import ./bar;\nin { inherit foo bar; }\n";
    let result = extract_nix("default.nix", source);
    assert_eq!(names(&result, EdgeKind::Imports), ["./foo.nix", "./bar"]);
}

/// Fork __tests__/resolution.test.ts:6179-6232; languages/nix.ts function and call scope rules.
#[test]
fn nix_lexical_call_resolution_preconditions() {
    let source = "{ lib, ... }:\nlet\n  inherit (lib) mkOption;\n  mkPort = default: mkOption { inherit default; };\nin\n{\n  options.alpha.port = mkPort 8080;\n}\n";
    let result = extract_nix("alpha.nix", source);
    let function = named(&result, NodeKind::Function, "mkPort").expect("mkPort function");
    assert!(named(&result, NodeKind::Variable, "mkOption").is_some());
    let file = result.nodes.iter().find(|n| n.kind == NodeKind::File).expect("file node");
    for (from, name) in [(&function.id, "mkOption"), (&file.id, "mkPort")] {
        assert!(result.unresolved_references.iter().any(|r| r.from_node_id == *from && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == name), "missing {name} call from {from}");
    }
}
