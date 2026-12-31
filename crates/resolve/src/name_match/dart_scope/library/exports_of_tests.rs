// codechi:test zit
//! Fork `dart-libraries.ts:639-676`: `exportsOf`.

use std::collections::{BTreeSet, HashMap};

use super::exports_of::exports_of;
use super::library_test_support::with_files;
use super::name_filter::NameFilter;

#[test]
fn dart_exports_follow_chains_with_their_filters() {
    let files = [
        ("lib/barrel.dart", "export 'mid.dart' show a, b;\n"),
        ("lib/mid.dart", "export 'leaf.dart' hide b;\n"),
        ("lib/leaf.dart", "void a() {}\n"),
    ];
    let (namespace, _) = with_files(&files, |cx| exports_of("lib/barrel.dart", cx, &mut HashMap::new()));
    assert_eq!(namespace["lib/barrel.dart"], vec![NameFilter::EVERY]);
    let ab: BTreeSet<String> = ["a".to_owned(), "b".to_owned()].into();
    assert_eq!(namespace["lib/mid.dart"], vec![NameFilter::new(Some(ab.clone()), None)]);
    let b: BTreeSet<String> = ["b".to_owned()].into();
    assert_eq!(namespace["lib/leaf.dart"], vec![NameFilter::new(Some(ab), Some(b))]);
}

#[test]
fn dart_an_export_cycle_ends_with_both_libraries() {
    let files = [("lib/a.dart", "export 'b.dart';\n"), ("lib/b.dart", "export 'a.dart';\n")];
    let (namespace, _) = with_files(&files, |cx| exports_of("lib/a.dart", cx, &mut HashMap::new()));
    let mut exported: Vec<&String> = namespace.keys().collect();
    exported.sort();
    assert_eq!(exported, vec!["lib/a.dart", "lib/b.dart"]);
}
