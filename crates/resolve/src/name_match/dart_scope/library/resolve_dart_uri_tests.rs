// codechi:test zit
//! Fork `dart-libraries.ts:517-542`: `resolveDartUri`.

use super::library_test_support::with_files;
use super::resolve_dart_uri::resolve_dart_uri;

#[test]
fn dart_relative_uri_joins_the_files_directory() {
    let files = with_files(&[], |cx| resolve_dart_uri("lib/src/a.dart", "../b.dart", cx));
    assert_eq!(files, vec!["lib/b.dart".to_owned()]);
}

#[test]
fn dart_a_path_out_of_the_project_and_other_schemes_name_nothing() {
    assert!(with_files(&[], |cx| resolve_dart_uri("a.dart", "../b.dart", cx)).is_empty());
    assert!(with_files(&[], |cx| resolve_dart_uri("lib/a.dart", "dart:async", cx)).is_empty());
}

#[test]
fn dart_package_uri_is_lib_of_that_package() {
    let files = [("pkgs/tool/pubspec.yaml", "name: tool\n"), ("pkgs/tool/lib/t.dart", "")];
    let resolved = with_files(&files, |cx| resolve_dart_uri("app/main.dart", "package:tool/src/t.dart", cx));
    assert_eq!(resolved, vec!["pkgs/tool/lib/src/t.dart".to_owned()]);
    assert!(with_files(&files, |cx| resolve_dart_uri("app/main.dart", "package:flutter/material.dart", cx)).is_empty());
}

#[test]
fn dart_a_repeated_package_name_prefers_the_importers_own() {
    let files = [
        ("a/pubspec.yaml", "name: repo\n"),
        ("a/lib/x.dart", ""),
        ("b/pubspec.yaml", "name: repo\n"),
        ("b/lib/x.dart", ""),
    ];
    let resolved = with_files(&files, |cx| resolve_dart_uri("b/lib/x.dart", "package:repo/y.dart", cx));
    assert_eq!(resolved, vec!["b/lib/y.dart".to_owned()]);
}

#[test]
fn dart_a_repeated_package_name_follows_the_path_dependency() {
    let files = [
        ("one/pubspec.yaml", "name: app\ndependencies:\n  repo:\n    path: ../b\n"),
        ("one/lib/main.dart", ""),
        ("a/pubspec.yaml", "name: repo\n"),
        ("a/lib/x.dart", ""),
        ("b/pubspec.yaml", "name: repo\n"),
        ("b/lib/x.dart", ""),
    ];
    let resolved = with_files(&files, |cx| resolve_dart_uri("one/lib/main.dart", "package:repo/x.dart", cx));
    assert_eq!(resolved, vec!["b/lib/x.dart".to_owned()]);
}
