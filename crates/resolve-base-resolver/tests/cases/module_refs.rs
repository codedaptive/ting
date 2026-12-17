//! `is_js_bare_module_ref`, `js_module_file`, `resolve_module_import_to_file` and `re_export_source`.

use serde_json::json;

use resolve_base_resolver::JsImportResolver;
use crate::fixtures::{decl, project};
use resolve_base_model::test_support::uref;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;

fn imports(name: &str, file: &str) -> UnresolvedRef {
    uref(
        file,
        name,
        EdgeKind::Imports.into(),
        file,
        Language::Typescript,
        1,
    )
}

fn app() -> resolve_context_memory::MemoryContext {
    let mut ctx = project(
        &[
            ("src/config.ts", "export const themes = [];\n"),
            ("src/themes/index.ts", ""),
            ("src/use.ts", "import { themes } from 'config';\nimport { x } from 'lodash';\nimport * as ns from './config';\nimport Cfg from './config';\n"),
            ("src/barrel.ts", "export { a } from './a';\nexport { b as c } from './b';\nexport { a as d } from './other';\n"),
        ],
        vec![decl(NodeKind::Constant, "themes", "src/config.ts", 1, true)],
    );
    ctx.add_disk_file(
        "tsconfig.json",
        &json!({"compilerOptions": {"baseUrl": "src"}}).to_string(),
    );
    ctx
}

#[test]
fn a_bare_module_is_a_module_only_when_no_binding_has_its_name() {
    let ctx = app();
    let resolver = JsImportResolver::new();
    // `config` is the module of the import of `themes`; `themes` is a binding, though a folder has its name.
    assert!(resolver.is_js_bare_module_ref(&imports("config", "src/use.ts"), &ctx));
    assert!(!resolver.is_js_bare_module_ref(&imports("themes", "src/use.ts"), &ctx));
    assert!(!resolver.is_js_bare_module_ref(&imports("./config", "src/use.ts"), &ctx));
    assert!(!resolver.is_js_bare_module_ref(&imports("stranger", "src/use.ts"), &ctx));
}

#[test]
fn js_module_file_names_a_path_or_a_bare_module_that_finds_a_project_file() {
    let ctx = app();
    let resolver = JsImportResolver::new();
    assert_eq!(
        resolver
            .js_module_file(&imports("config", "src/use.ts"), &ctx)
            .as_deref(),
        Some("src/config.ts")
    );
    assert_eq!(
        resolver
            .js_module_file(&imports("./config", "src/use.ts"), &ctx)
            .as_deref(),
        Some("src/config.ts")
    );
    assert_eq!(
        resolver.js_module_file(&imports("lodash", "src/use.ts"), &ctx),
        None
    );
    // The file itself is no module of its own.
    assert_eq!(
        resolver.js_module_file(&imports("./use", "src/use.ts"), &ctx),
        None
    );
    let call = uref(
        "f",
        "./config",
        EdgeKind::Calls.into(),
        "src/use.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(resolver.js_module_file(&call, &ctx), None);
}

#[test]
fn a_namespace_or_default_binding_links_the_module_file_and_a_named_one_does_not() {
    let ctx = app();
    let resolver = JsImportResolver::new();
    for local in ["ns", "Cfg"] {
        let found = resolver.resolve_module_import_to_file(&imports(local, "src/use.ts"), &ctx);
        assert_eq!(
            found.map(|f| f.target_node_id).as_deref(),
            Some("src/config.ts@src/config.ts:1"),
            "{local}"
        );
    }
    assert!(resolver
        .resolve_module_import_to_file(&imports("themes", "src/use.ts"), &ctx)
        .is_none());
    let vue = uref(
        "src/use.ts",
        "ns",
        EdgeKind::Imports.into(),
        "src/use.ts",
        Language::Vue,
        1,
    );
    assert!(resolver.resolve_module_import_to_file(&vue, &ctx).is_none());
}

#[test]
fn the_re_export_source_is_the_one_module_that_passes_the_name_on() {
    let ctx = app();
    let resolver = JsImportResolver::new();
    let r = |name| imports(name, "src/barrel.ts");
    assert_eq!(resolver.re_export_source("a", &r("a"), &ctx), None); // './a' and './other' both pass `a` on
    assert_eq!(
        resolver.re_export_source("b", &r("b"), &ctx).as_deref(),
        Some("./b")
    );
    assert_eq!(resolver.re_export_source("c", &r("c"), &ctx), None); // `c` is what the barrel calls it, not the module
}

#[test]
fn import_kinds_and_cache_scope() {
    use resolve_base_resolver::{is_cobol_copybook_ref, is_js_path_import_ref};
    let mut reference = imports("./config", "src/use.ts");
    assert!(is_js_path_import_ref(&reference));
    assert!(!is_cobol_copybook_ref(&reference));
    reference.reference_name = "pkg".into();
    assert!(!is_js_path_import_ref(&reference));
    reference.language = Language::Cobol;
    assert!(is_cobol_copybook_ref(&reference));
    reference.reference_kind = EdgeKind::Calls.into();
    assert!(!is_cobol_copybook_ref(&reference));
    let resolver = JsImportResolver::new();
    let empty = resolve_context_memory::MemoryContext::default();
    let path = |run: &JsImportResolver, ctx: &resolve_context_memory::MemoryContext| run.resolve_path(ctx, "./config", "src/use.ts", Language::Typescript);
    assert!(std::ptr::eq(resolver.config(), resolver.config()));
    assert_eq!(path(&resolver, &app()).as_deref(), Some("src/config.ts"));
    assert_eq!(path(&resolver, &empty).as_deref(), Some("src/config.ts"));
    assert_eq!(path(&JsImportResolver::new(), &empty), None);
}
