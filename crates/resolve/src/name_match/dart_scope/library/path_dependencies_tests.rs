// codechi:test zit
//! Fork `dart-libraries.ts:495-514`: `pathDependencies`.

use super::library_test_support::with_files;
use super::path_dependencies::path_dependencies;
use super::pub_package::PubPackage;

#[test]
fn dart_overrides_and_pubspec_paths_resolve_from_the_package_root_once() {
    let files = [
        ("apps/one/pubspec_overrides.yaml", "dependency_overrides:\n  repo:\n    path: ../../packages/repo/\n"),
        ("apps/one/pubspec.yaml", "dependencies:\n  repo:\n    path: ../../packages/repo\n  out:\n    path: ../../../x\n"),
    ];
    let one = PubPackage { name: "one".into(), root: "apps/one".into() };
    assert_eq!(with_files(&files, |cx| path_dependencies(&one, "repo", cx)), vec!["packages/repo".to_owned()]);
    assert!(with_files(&files, |cx| path_dependencies(&one, "out", cx)).is_empty());
}

#[test]
fn dart_absolute_and_drive_paths_count_as_none() {
    let files = [("pubspec.yaml", "dependencies:\n  a:\n    path: /abs\n  b:\n    path: C:\\x\n")];
    let root = PubPackage { name: "app".into(), root: String::new() };
    assert!(with_files(&files, |cx| path_dependencies(&root, "a", cx)).is_empty());
    assert!(with_files(&files, |cx| path_dependencies(&root, "b", cx)).is_empty());
}

#[test]
fn dart_a_path_to_the_project_root_is_the_empty_directory() {
    let files = [("tool/pubspec.yaml", "dependencies:\n  app:\n    path: ..\n")];
    let tool = PubPackage { name: "tool".into(), root: "tool".into() };
    assert_eq!(with_files(&files, |cx| path_dependencies(&tool, "app", cx)), vec![String::new()]);
}
