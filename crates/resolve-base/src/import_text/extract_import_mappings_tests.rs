// codechi:test zut
//! Port of import-default-as.test.ts, import-type-modifier.test.ts and resolution.test.ts's JS/TS mapping cases.

use super::extract_import_mappings;
use ::shared::Language;

fn tsx(source: &str) -> Vec<String> {
    mappings(source, Language::Tsx)
}

fn mappings(source: &str, language: Language) -> Vec<String> {
    extract_import_mappings("src/a.tsx", source, language)
        .iter()
        .map(|m| {
            let default = if m.is_default { " default" } else { "" };
            let ns = if m.is_namespace { " ns" } else { "" };
            format!("{}<{}{default}{ns}", m.local_name, m.exported_name)
        })
        .collect()
}

fn ts(source: &str) -> Vec<String> {
    mappings(source, Language::Typescript)
        .into_iter()
        .map(|m| {
            m.replace(" default", "")
                .replace(" ns", "")
                .replace("* ns", "*")
        })
        .collect()
}

fn bindings(source: &str) -> Vec<String> {
    extract_import_mappings("src/a.ts", source, Language::Typescript)
        .iter()
        .map(|m| {
            format!(
                "{}<{}{}",
                m.local_name,
                m.exported_name,
                if m.is_namespace { " ns" } else { "" }
            )
        })
        .collect()
}

#[test]
fn zut_default_as_beside_a_named_import_across_lines_with_a_trailing_comma() {
    let source = "import {\n  default as AppRoot,\n  ErrorBoundary as AppRootErrorBoundary,\n} from './routes/app/root';\n";
    assert_eq!(
        tsx(source),
        [
            "AppRoot<default default",
            "AppRootErrorBoundary<ErrorBoundary"
        ]
    );
}

#[test]
fn zut_default_as_alone_type_only_and_next_to_a_default_binding() {
    assert_eq!(
        tsx("import { default as Settings } from './settings';\n"),
        ["Settings<default default"]
    );
    assert_eq!(
        tsx("import type { default as Config } from './config';\n"),
        ["Config<default default"]
    );
    assert_eq!(
        tsx("import { type default as Config } from './config';\n"),
        ["Config<default default"]
    );
    let mixed = "import Main, { default as Again, helper } from './main';\n";
    assert_eq!(
        tsx(mixed),
        [
            "Main<default default",
            "Again<default default",
            "helper<helper"
        ]
    );
}

#[test]
fn zut_only_the_export_named_exactly_default() {
    let source = "import { defaults as d, defaultTheme as theme } from './theme';\n";
    assert_eq!(tsx(source), ["d<defaults", "theme<defaultTheme"]);
}

#[test]
fn zut_in_a_svelte_or_vue_script_block_too() {
    let sfc =
        "<script>\n  import { default as Card } from './Card.svelte';\n</script>\n\n<Card />\n";
    assert_eq!(mappings(sfc, Language::Svelte), ["Card<default default"]);
    assert_eq!(mappings(sfc, Language::Vue), ["Card<default default"]);
    assert_eq!(mappings(sfc, Language::Astro), ["Card<default default"]);
}

#[test]
fn zut_a_type_only_import_binds_its_names_never_type() {
    assert_eq!(
        bindings("import type { enumUtil } from './helpers/enumUtil.js';\n"),
        ["enumUtil<enumUtil"]
    );
    assert_eq!(bindings("import type * as z from './z';\n"), ["z<* ns"]);
    assert_eq!(bindings("import type Foo from './foo';\n"), ["Foo<default"]);
}

#[test]
fn zut_an_inline_type_modifier_is_not_part_of_the_name() {
    assert_eq!(
        bindings("import { util, type objectUtil } from './helpers/util.js';\n"),
        ["util<util", "objectUtil<objectUtil"]
    );
    assert_eq!(bindings("import { type A as B } from './ab';\n"), ["B<A"]);
}

#[test]
fn zut_a_default_import_named_type_is_still_one() {
    assert_eq!(bindings("import type from './type';\n"), ["type<default"]);
    assert_eq!(bindings("import type  from './type';\n"), ["type<default"]);
}

#[test]
fn zut_dollar_names_are_bound_whole() {
    assert_eq!(
        bindings("import items$ from './store';\n"),
        ["items$<default"]
    );
    assert_eq!(
        bindings("import $store from './store';\n"),
        ["$store<default"]
    );
    assert_eq!(bindings("import * as ns$ from './ns';\n"), ["ns$<* ns"]);
    assert_eq!(
        bindings("import $, { ajax } from 'jquery';\n"),
        ["$<default", "ajax<ajax"]
    );
    assert_eq!(
        bindings("import dflt$, * as $ns from './both';\n"),
        ["dflt$<default", "$ns<* ns"]
    );
}

#[test]
fn zut_aliased_and_type_only_dollar_imports_bind_the_whole_name() {
    assert_eq!(
        bindings("import { a$ as b$, a as $b, default as items$ } from './ab';\n"),
        ["b$<a$", "$b<a", "items$<default"]
    );
    assert_eq!(bindings("import type $T from './t';\n"), ["$T<default"]);
    assert_eq!(
        bindings("import { type $T, type U$ as V$ } from './t';\n"),
        ["$T<$T", "V$<U$"]
    );
    // `from$` is a name, not the `from` that ends a bare `import type from ...`
    assert_eq!(
        bindings("import type from$ from './t';\n"),
        ["from$<default"]
    );
}

#[test]
fn zut_a_code_generators_template_substitution_is_no_binding() {
    assert!(bindings("const code = `import ${name} from '${src}'`;\n").is_empty());
    assert!(bindings("const code = `import type ${name} from '${src}'`;\n").is_empty());
}

#[test]
fn zut_a_commonjs_destructuring_binds_the_whole_name() {
    assert_eq!(
        bindings("const { a$: b$, a: $c, d$ } = require('./r');\n"),
        ["b$<a$", "$c<a", "d$<d$"]
    );
}

#[test]
fn zut_extracts_js_ts_import_mappings() {
    let content = "\nimport { foo } from './foo';\nimport bar from '../bar';\nimport * as utils from './utils';\nimport { baz, qux } from './baz';\n";
    assert_eq!(
        ts(content),
        ["foo<foo", "bar<default", "utils<*", "baz<baz", "qux<qux"]
    );
}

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
fn zut_other_languages_return_nothing_for_now() {
    assert!(mappings("import \"example.com/a/b\"", Language::Go).is_empty());
}

#[test]
fn zut_consecutive_statements_are_found_in_order() {
    let source = "import a from './a'; import { b } from './b'; const x = require('./c');";
    assert_eq!(bindings(source), ["a<default", "b<b", "x<default"]);
}
