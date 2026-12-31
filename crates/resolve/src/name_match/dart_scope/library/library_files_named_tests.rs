// codechi:test zit
//! Fork `dart-libraries.ts:556-570`: `libraryFilesNamed`.

use super::library_files_named::library_files_named;
use super::library_test_support::with_files;

#[test]
fn dart_finds_the_files_declaring_a_library_name() {
    let files = [("lib/a.dart", "library app.core;\n"), ("lib/b.dart", "library other;\n"), ("lib/c.dart", "library;\n")];
    assert_eq!(with_files(&files, |cx| library_files_named("app.core", cx)), vec!["lib/a.dart".to_owned()]);
    assert!(with_files(&files, |cx| library_files_named("", cx)).is_empty());
}
