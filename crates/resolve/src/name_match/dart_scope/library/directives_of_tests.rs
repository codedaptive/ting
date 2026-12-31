// codechi:test zit
//! Fork `dart-libraries.ts:407-414`: `directivesOf`.

use super::directives_of::directives_of;
use super::library_test_support::with_files;

#[test]
fn dart_reads_a_files_directives() {
    let parts = with_files(&[("lib/a.dart", "part 'b.dart';\n")], |cx| {
        directives_of("lib/a.dart", cx).map(|d| d.parts.clone())
    });
    assert_eq!(parts, Some(vec!["b.dart".to_owned()]));
}

#[test]
fn dart_an_unreadable_file_has_none() {
    assert!(with_files(&[], |cx| directives_of("lib/missing.dart", cx)).is_none());
}
