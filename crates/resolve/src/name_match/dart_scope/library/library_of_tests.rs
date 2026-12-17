// codechi:test zit
//! Fork `dart-libraries.ts:584-602`: `libraryOf`.

use super::library_of::library_of;
use super::library_test_support::with_files;

#[test]
fn dart_a_part_chain_ends_at_its_library() {
    let files = [
        ("lib/main.dart", "part 'a.dart';\n"),
        ("lib/a.dart", "part of 'main.dart';\npart 'b.dart';\n"),
        ("lib/b.dart", "part of 'a.dart';\n"),
    ];
    assert_eq!(with_files(&files, |cx| library_of("lib/b.dart", cx)).as_deref(), Some("lib/main.dart"));
    assert_eq!(with_files(&files, |cx| library_of("lib/main.dart", cx)).as_deref(), Some("lib/main.dart"));
}

#[test]
fn dart_a_part_cycle_and_an_unreadable_file_have_no_library() {
    let files = [("lib/a.dart", "part of 'b.dart';\n"), ("lib/b.dart", "part of 'a.dart';\n")];
    assert_eq!(with_files(&files, |cx| library_of("lib/a.dart", cx)), None);
    assert_eq!(with_files(&files, |cx| library_of("lib/missing.dart", cx)), None);
}
