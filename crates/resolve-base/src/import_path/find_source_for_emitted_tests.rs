// codechi:test zut
//! `find_source_for_emitted`: the source an emitted extension stands for.

use super::find_source_for_emitted::find_source_for_emitted;
use ::shared::Language;

fn has(files: &'static [&'static str]) -> impl Fn(&str) -> bool {
    move |f| files.contains(&f)
}

#[test]
fn js_stands_for_ts_tsx_then_d_ts_in_that_order() {
    let found = find_source_for_emitted(
        "a/x.js",
        Language::Typescript,
        &has(&["a/x.tsx", "a/x.d.ts"]),
    );
    assert_eq!(found.as_deref(), Some("a/x.tsx"));
    let found = find_source_for_emitted("a/x.js", Language::Typescript, &has(&["a/x.d.ts"]));
    assert_eq!(found.as_deref(), Some("a/x.d.ts"));
}

#[test]
fn only_the_first_matching_emitted_extension_is_tried() {
    assert_eq!(
        find_source_for_emitted("a/x.jsx", Language::Tsx, &has(&["a/x.ts"])),
        None
    );
}

#[test]
fn a_language_without_typescript_emit_has_no_remap() {
    assert_eq!(
        find_source_for_emitted("a/x.js", Language::Python, &has(&["a/x.ts"])),
        None
    );
}
