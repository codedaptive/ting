// codechi:test zit
//! Fork `dart-libraries.ts:708-739`: `importedFilters`.

use std::collections::BTreeSet;

use super::imported_filters::imported_filters;
use super::library_test_support::with_files;
use super::name_filter::NameFilter;
use super::scope_of::scope_of;

const FILES: [(&str, &str); 3] = [
    ("pubspec.yaml", "name: app\n"),
    ("lib/main.dart", "import 'tool.dart' show run;\nimport 'other.dart' as o;\n"),
    ("lib/tool.dart", "void run() {}\n"),
];

fn filters(prefix: &str, decl: &str) -> Option<Vec<NameFilter>> {
    with_files(&FILES, |cx| {
        let scope = scope_of("lib/main.dart", cx).expect("a known library");
        imported_filters("lib/main.dart", &scope, prefix, decl, cx)
    })
}

#[test]
fn dart_an_unprefixed_import_brings_its_files_names_through_its_filter() {
    let run: BTreeSet<String> = ["run".to_owned()].into();
    assert_eq!(filters("", "lib/tool.dart"), Some(vec![NameFilter::new(Some(run), None)]));
}

#[test]
fn dart_a_file_no_import_reaches_has_no_filter() {
    assert_eq!(filters("", "lib/other.dart"), Some(Vec::new()));
}

#[test]
fn dart_a_prefix_no_import_has_is_none() {
    assert_eq!(filters("q", "lib/tool.dart"), None);
    assert_eq!(filters("o", "lib/tool.dart"), Some(Vec::new()));
}
