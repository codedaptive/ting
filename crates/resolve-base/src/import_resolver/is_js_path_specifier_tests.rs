// codechi:test rit
//! `is_js_path_specifier` and `is_js_path_import_ref`.

use super::is_js_path_import_ref::is_js_path_import_ref;
use super::is_js_path_specifier::is_js_path_specifier;
use crate::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

#[test]
fn paths_aliases_and_scoped_packages_are_path_specifiers() {
    for s in [
        "./x",
        "../x",
        ".",
        "..",
        "@/lib/x",
        "~/x",
        "$lib/x",
        "@excalidraw/common",
        "/rooted/x",
    ] {
        assert!(is_js_path_specifier(s), "{s}");
    }
}

#[test]
fn a_bare_name_or_a_spaced_text_is_not() {
    for s in ["react", "lodash", "Foo", "a b/c"] {
        assert!(!is_js_path_specifier(s), "{s}");
    }
}

#[test]
fn only_an_imports_reference_in_an_es_language_counts() {
    let make = |name, kind, lang| uref("f", name, ReferenceKind::Edge(kind), "a.ts", lang, 1);
    assert!(is_js_path_import_ref(&make(
        "./x",
        EdgeKind::Imports,
        Language::Typescript
    )));
    assert!(is_js_path_import_ref(&make(
        "./x",
        EdgeKind::Imports,
        Language::Svelte
    )));
    assert!(!is_js_path_import_ref(&make(
        "./x",
        EdgeKind::Calls,
        Language::Typescript
    )));
    assert!(!is_js_path_import_ref(&make(
        "./x",
        EdgeKind::Imports,
        Language::Python
    )));
}
