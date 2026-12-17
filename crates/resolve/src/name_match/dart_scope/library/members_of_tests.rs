// codechi:test zit
//! Fork `dart-libraries.ts:605-622`: `membersOf`.

use super::library_test_support::with_files;
use super::members_of::members_of;

#[test]
fn dart_a_library_is_itself_and_its_parts_theirs_included_each_once() {
    let files = [
        ("lib/main.dart", "part 'a.dart';\npart 'a.dart';\n"),
        ("lib/a.dart", "part of 'main.dart';\npart 'b.dart';\n"),
        ("lib/b.dart", "part of 'a.dart';\n"),
    ];
    let members = with_files(&files, |cx| members_of("lib/main.dart", cx));
    assert_eq!(*members, vec!["lib/main.dart".to_owned(), "lib/a.dart".to_owned(), "lib/b.dart".to_owned()]);
}
