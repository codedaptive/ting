//! Port of import-default-as.test.ts, import-type-modifier.test.ts and resolution.test.ts's JS/TS mapping cases.

use resolve_base_imports::extract_import_mappings;
use ::shared_model::Language;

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
fn zut_in_a_svelte_or_vue_script_block_too() {
    let sfc =
        "<script>\n  import { default as Card } from './Card.svelte';\n</script>\n\n<Card />\n";
    assert_eq!(mappings(sfc, Language::Svelte), ["Card<default default"]);
    assert_eq!(mappings(sfc, Language::Vue), ["Card<default default"]);
    assert_eq!(mappings(sfc, Language::Astro), ["Card<default default"]);
}

#[test]
fn zut_a_default_import_named_type_is_still_one() {
    assert_eq!(bindings("import type from './type';\n"), ["type<default"]);
    assert_eq!(bindings("import type  from './type';\n"), ["type<default"]);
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

mod specifiers;
