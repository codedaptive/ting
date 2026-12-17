//! Port of re-export extraction: named, wildcard and namespace forms, TypeScript `type` modifiers, comments.

use resolve_base_imports::extract_re_exports;
use resolve_base_model::types::ReExport;
use ::shared_model::Language;

fn named(exported: &str, original: &str, source: &str) -> ReExport {
    ReExport::Named {
        exported_name: exported.into(),
        original_name: original.into(),
        source: source.into(),
    }
}

fn reexports(content: &str) -> Vec<ReExport> {
    extract_re_exports(content, Language::Typescript)
}

#[test]
fn zut_a_re_export_names_the_whole_dollar_name() {
    let got = reexports("export { a$, $b as c$, default as $store } from './x';\n");
    assert_eq!(
        got,
        [
            named("a$", "a$", "./x"),
            named("c$", "$b", "./x"),
            named("$store", "default", "./x")
        ]
    );
}

#[test]
fn zut_wildcards_come_before_named_and_type_modifiers_are_dropped() {
    let got = reexports("export { a } from './a';\nexport * from './w';\nexport type { T } from './t';\nexport { type U as V } from './u';");
    assert_eq!(
        got,
        [
            ReExport::Wildcard {
                source: "./w".into()
            },
            named("a", "a", "./a"),
            named("T", "T", "./t"),
            named("V", "U", "./u")
        ]
    );
}

#[test]
fn zut_comments_make_no_phantom_re_export() {
    let got = reexports("// export { x } from './gone';\n/* export * from './old'; */\nexport { y /* , z */ } from './y';");
    assert_eq!(got, [named("y", "y", "./y")]);
}

#[test]
fn zut_a_local_export_or_a_longer_word_is_not_a_re_export() {
    assert!(reexports(
        "export { a };\nexport const b = 1;\nexports * from './x';\nfoo.export { a } from './x';"
    )
    .is_empty());
}

#[test]
fn zut_python_reads_no_js_export_syntax() {
    assert!(extract_re_exports("export { a } from './a';", Language::Python).is_empty());
    assert_eq!(
        extract_re_exports("export { a } from './a';", Language::Arkts).len(),
        1
    );
}

#[test]
fn python_forwards_aliases_and_wildcards_but_no_examples_in_comments_or_docstrings() {
    let text = "# from a import x\n\"\"\"\nfrom b import y\n\"\"\"\nfrom .impl import foo as bar\nfrom .more import *";
    assert_eq!(extract_re_exports(text, Language::Python), [
        named("bar", "foo", ".impl"),
        ReExport::Wildcard { source: ".more".into() },
    ]);
}
