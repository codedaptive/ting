use super::*;

#[test]
fn zut_the_mapping_carries_its_source_and_flags() {
    let m = &extract_import_mappings(
        "a.ts",
        "import d, { a as b } from './m';\nimport * as n from \"./n\";",
        Language::Typescript,
    );
    assert_eq!(
        (m[0].source.as_str(), m[0].is_default, m[0].is_namespace),
        ("./m", true, false)
    );
    assert_eq!(
        (
            m[1].local_name.as_str(),
            m[1].exported_name.as_str(),
            m[1].is_default
        ),
        ("b", "a", false)
    );
    assert_eq!(
        (
            m[2].source.as_str(),
            m[2].is_namespace,
            m[2].resolved_path.is_none()
        ),
        ("./n", true, true)
    );
}

#[test]
fn zut_comments_in_a_list_cannot_split_it_and_a_jsdoc_import_loses_its_line_prefixes() {
    assert_eq!(
        bindings("import { a /* x, y */, b // z\n } from './m';"),
        ["a<a", "b<b"]
    );
    assert_eq!(
        bindings("/**\n * @import {\n *   A,\n *   B\n * } from './types'\n */"),
        ["A<A", "B<B"]
    );
}

#[test]
fn zut_string_named_specifiers_and_side_effect_imports() {
    assert_eq!(
        bindings("import { \"my-fn\" as run, \"a,b\" as c } from './m';"),
        ["run<my-fn", "c<a,b"]
    );
    assert!(bindings("import './polyfills';\nimport('./lazy');\n").is_empty());
}

#[test]
fn zut_only_a_whole_word_import_counts() {
    assert!(bindings("const reimport = 1; foo.import { a } from 'x'; $import a from 'y'; important { a } from 'z'").is_empty());
    assert_eq!(bindings("import{a}from'./m'"), ["a<a"]);
    assert_eq!(bindings("import*as n from'./m'"), ["n<* ns"]);
}

#[test]
fn zut_consecutive_statements_are_found_in_order() {
    let source = "import a from './a'; import { b } from './b'; const x = require('./c');";
    assert_eq!(bindings(source), ["a<default", "b<b", "x<default"]);
}

#[test]
fn quoted_names_decode_escapes_and_keep_the_letter_of_a_malformed_escape() {
    assert_eq!(
        bindings(r#"import { "\x41\u00e9" as good, "\xG1" as bad, "\u0" as short } from './m';"#),
        ["good<Aé", "bad<xG1", "short<u0"]
    );
    for broken in ["import { a from './m';", "import { a } from ;", "import { } from './m';"] {
        assert!(bindings(broken).is_empty(), "{broken}");
    }
}
