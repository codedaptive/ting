// codechi:test zit
//! Fork `dart-libraries.ts:684-701`: `scopeOf`.

use super::library_test_support::with_files;
use super::scope_of::scope_of;

#[test]
fn dart_a_parts_scope_is_its_library_and_its_importers_run_up_to_it() {
    let files = [
        ("pubspec.yaml", "name: app\n"),
        ("lib/main.dart", "part 'a.dart';\n"),
        ("lib/a.dart", "part of 'main.dart';\n"),
    ];
    let scope = with_files(&files, |cx| scope_of("lib/a.dart", cx)).expect("a known library");
    assert!(scope.own.contains("lib/main.dart") && scope.own.contains("lib/a.dart"));
    assert_eq!(scope.importers, vec!["lib/a.dart".to_owned(), "lib/main.dart".to_owned()]);
}

#[test]
fn dart_a_file_in_no_package_has_no_scope() {
    assert!(with_files(&[("lib/main.dart", "")], |cx| scope_of("lib/main.dart", cx)).is_none());
}
