// codechi:test zit
//! Fork `dart-libraries.ts:573-581`: `partParent`.

use super::dart_part_of::DartPartOf;
use super::library_test_support::with_files;
use super::part_parent::part_parent;

#[test]
fn dart_part_of_a_uri_is_that_readable_file() {
    let files = [("lib/main.dart", "part 'p.dart';\n"), ("lib/p.dart", "part of 'main.dart';\n")];
    let parent = with_files(&files, |cx| part_parent("lib/p.dart", &DartPartOf::Uri("main.dart".into()), cx));
    assert_eq!(parent.as_deref(), Some("lib/main.dart"));
    let missing = with_files(&files, |cx| part_parent("lib/p.dart", &DartPartOf::Uri("gone.dart".into()), cx));
    assert_eq!(missing, None);
}

#[test]
fn dart_of_two_libraries_by_name_the_one_listing_the_part() {
    let files = [
        ("lib/a.dart", "library app;\n"),
        ("lib/b.dart", "library app;\npart 'p.dart';\n"),
        ("lib/p.dart", "part of app;\n"),
    ];
    let parent = with_files(&files, |cx| part_parent("lib/p.dart", &DartPartOf::Name("app".into()), cx));
    assert_eq!(parent.as_deref(), Some("lib/b.dart"));
}
