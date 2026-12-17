// codechi:test zit
//! Fork `dart-libraries.ts:442-458`: `packagesNamed`.

use super::library_test_support::with_files;
use super::packages_named::packages_named;

#[test]
fn dart_every_package_of_a_name_holding_a_dart_file() {
    let files = [
        ("a/pubspec.yaml", "name: repo\n"),
        ("a/lib/x.dart", ""),
        ("b/pubspec.yaml", "name: repo\n"),
        ("b/lib/y.dart", ""),
        ("c/pubspec.yaml", "name: repo\n"),
    ];
    let mut roots: Vec<String> = with_files(&files, |cx| packages_named("repo", cx)).into_iter().map(|p| p.root).collect();
    roots.sort();
    assert_eq!(roots, vec!["a".to_owned(), "b".to_owned()]);
}

#[test]
fn dart_an_unknown_name_has_no_package() {
    let files = [("pubspec.yaml", "name: app\n"), ("lib/a.dart", "")];
    assert!(with_files(&files, |cx| packages_named("other", cx)).is_empty());
}
