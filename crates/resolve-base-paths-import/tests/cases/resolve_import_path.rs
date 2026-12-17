//! Port of resolution.test.ts 570-612, import-emitted-specifier.test.ts 33-72 and the `resolveImportPath` cases of
//! tsconfig-baseurl-imports.test.ts. Configs are real tsconfig files in a `MemoryContext`, not stubbed alias maps.

use serde_json::json;

use resolve_base_paths_import::resolve_import_path;
use crate::fixtures::project;
use resolve_context_memory::MemoryContext;
use resolve_base_config::ProjectConfig;
use ::shared_model::Language;

fn resolve(import: &str, from: &str, language: Language, ctx: &MemoryContext) -> Option<String> {
    resolve_import_path(import, from, language, ctx, &ProjectConfig::default())
}

fn base_url(dir: &str) -> serde_json::Value {
    json!({"compilerOptions": {"baseUrl": dir}})
}

#[test]
fn relative_paths_choose_real_files_before_index_files_and_emitted_names() {
    let ctx = project(&[
        "src/components/utils.ts", "src/components/utils/index.ts", "src/helpers.ts", "src/helpers/index.ts",
        "src/lib/index.ts", "src/util.js", "src/util.ts", "src/View.tsx", "src/esm.mts", "src/cjs.cts",
    ], &[]);
    for (path, expected) in [
        ("./utils", Some("src/components/utils.ts")),
        ("../helpers", Some("src/helpers.ts")),
        ("../lib", Some("src/lib/index.ts")),
        ("../util.js", Some("src/util.js")),
        ("../helpers.js", Some("src/helpers.ts")),
        ("../View.jsx", Some("src/View.tsx")),
        ("../esm.mjs", Some("src/esm.mts")),
        ("../cjs.cjs", Some("src/cjs.cts")),
        ("../missing.js", None),
        ("../../..", None),
    ] {
        assert_eq!(resolve(path, "src/components/a.tsx", Language::Tsx, &ctx).as_deref(), expected, "{path}");
    }
}

#[test]
fn require_of_the_project_root_uses_only_its_index() {
    let ctx = project(&["index.js", "lib/a.js"], &[]);
    assert_eq!(resolve("..", "lib/a.js", Language::Javascript, &ctx).as_deref(), Some("index.js"));
    let ctx = project(&["lib/a.js", "other.js"], &[]);
    assert_eq!(resolve("..", "lib/a.js", Language::Javascript, &ctx), None);
}

#[test]
fn maps_an_aliased_js_specifier_through_tsconfig_paths() {
    let ctx = project(
        &["src/main.ts", "src/lib/util.ts"],
        &[(
            "tsconfig.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@/*": ["src/*"]}}}),
        )],
    );
    assert_eq!(
        resolve("@/lib/util.js", "src/main.ts", Language::Typescript, &ctx).as_deref(),
        Some("src/lib/util.ts")
    );
}

#[test]
fn a_language_outside_the_es_family_and_c_resolves_nothing() {
    let ctx = project(&["pkg/a.py", "pkg/b.ts"], &[]);
    assert_eq!(resolve("./b.js", "pkg/a.py", Language::Python, &ctx), None);
}

mod project_scope;
mod roots;
