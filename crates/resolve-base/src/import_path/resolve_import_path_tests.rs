// codechi:test zit
//! Port of resolution.test.ts 570-612, import-emitted-specifier.test.ts 33-72 and the `resolveImportPath` cases of
//! tsconfig-baseurl-imports.test.ts. Configs are real tsconfig files in a `MemoryContext`, not stubbed alias maps.

use serde_json::json;

use super::resolve_import_path;
use super::test_fixture::project;
use crate::context::MemoryContext;
use crate::project_config::ProjectConfig;
use ::shared::Language;

fn resolve(import: &str, from: &str, language: Language, ctx: &MemoryContext) -> Option<String> {
    resolve_import_path(import, from, language, ctx, &ProjectConfig::default())
}

fn base_url(dir: &str) -> serde_json::Value {
    json!({"compilerOptions": {"baseUrl": dir}})
}

#[test]
fn resolves_relative_and_parent_directory_imports() {
    let ctx = project(
        &[
            "src/components/utils.ts",
            "src/components/utils/index.ts",
            "src/helpers.ts",
            "src/helpers/index.ts",
        ],
        &[],
    );
    let ts = Language::Typescript;
    assert_eq!(
        resolve("./utils", "src/components/Button.ts", ts, &ctx).as_deref(),
        Some("src/components/utils.ts")
    );
    assert_eq!(
        resolve("../helpers", "src/components/Button.ts", ts, &ctx).as_deref(),
        Some("src/helpers.ts")
    );
}

#[test]
fn a_directory_resolves_to_its_index_file() {
    let ctx = project(&["src/lib/index.ts", "src/main.ts"], &[]);
    assert_eq!(
        resolve("./lib", "src/main.ts", Language::Typescript, &ctx).as_deref(),
        Some("src/lib/index.ts")
    );
    assert_eq!(
        resolve("..", "src/lib/index.ts", Language::Typescript, &ctx),
        None
    );
}

#[test]
fn require_of_the_project_root_is_its_index_js() {
    let ctx = project(&["index.js", "lib/a.js"], &[]);
    assert_eq!(
        resolve("..", "lib/a.js", Language::Javascript, &ctx).as_deref(),
        Some("index.js")
    );
}

#[test]
fn maps_a_relative_js_specifier_onto_the_ts_source() {
    let ctx = project(&["shared/engine.ts", "shared/util.ts"], &[]);
    assert_eq!(
        resolve("./util.js", "shared/engine.ts", Language::Typescript, &ctx).as_deref(),
        Some("shared/util.ts")
    );
}

#[test]
fn prefers_a_real_js_file_over_the_remap() {
    let ctx = project(
        &["shared/engine.ts", "shared/util.js", "shared/util.ts"],
        &[],
    );
    assert_eq!(
        resolve("./util.js", "shared/engine.ts", Language::Typescript, &ctx).as_deref(),
        Some("shared/util.js")
    );
}

#[test]
fn maps_jsx_mjs_and_cjs_onto_their_typescript_sources() {
    let ctx = project(
        &["app/a.tsx", "app/View.tsx", "app/esm.mts", "app/cjs.cts"],
        &[],
    );
    let tsx = Language::Tsx;
    assert_eq!(
        resolve("./View.jsx", "app/a.tsx", tsx, &ctx).as_deref(),
        Some("app/View.tsx")
    );
    assert_eq!(
        resolve("./esm.mjs", "app/a.tsx", tsx, &ctx).as_deref(),
        Some("app/esm.mts")
    );
    assert_eq!(
        resolve("./cjs.cjs", "app/a.tsx", tsx, &ctx).as_deref(),
        Some("app/cjs.cts")
    );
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
fn an_emitted_specifier_naming_no_source_stays_unresolved() {
    let ctx = project(&["shared/engine.ts"], &[]);
    assert_eq!(
        resolve(
            "./missing.js",
            "shared/engine.ts",
            Language::Typescript,
            &ctx
        ),
        None
    );
}

#[test]
fn a_language_outside_the_es_family_and_c_resolves_nothing() {
    let ctx = project(&["pkg/a.py", "pkg/b.ts"], &[]);
    assert_eq!(resolve("./b.js", "pkg/a.py", Language::Python, &ctx), None);
}

#[test]
fn reads_a_nested_apps_base_url_down_to_an_index_jsx_berry() {
    let ctx = project(
        &[
            "vite/src/routes/MainRoutes.jsx",
            "vite/src/layout/MainLayout/index.jsx",
            "vite/src/views/dashboard/Default/index.jsx",
        ],
        &[("vite/tsconfig.json", base_url("src"))],
    );
    let from = "vite/src/routes/MainRoutes.jsx";
    assert_eq!(
        resolve("layout/MainLayout", from, Language::Jsx, &ctx).as_deref(),
        Some("vite/src/layout/MainLayout/index.jsx")
    );
    // A route table resolves a lazily loaded module as TypeScript, whatever it is written in.
    assert_eq!(
        resolve("views/dashboard/Default", from, Language::Typescript, &ctx).as_deref(),
        Some("vite/src/views/dashboard/Default/index.jsx")
    );
}

#[test]
fn reads_a_catch_all_star_from_the_configs_directory_mantis() {
    let ctx = project(
        &[
            "vite/src/routes/LoginRoutes.jsx",
            "vite/src/pages/auth/Register.jsx",
        ],
        &[(
            "vite/jsconfig.json",
            json!({"compilerOptions": {"paths": {"*": ["./src/*"]}}}),
        )],
    );
    assert_eq!(
        resolve(
            "pages/auth/Register",
            "vite/src/routes/LoginRoutes.jsx",
            Language::Jsx,
            &ctx
        )
        .as_deref(),
        Some("vite/src/pages/auth/Register.jsx")
    );
}

#[test]
fn reads_the_root_jsconfig_when_no_nearer_config_has_one_matx() {
    let ctx = project(
        &[
            "src/app/routes.jsx",
            "src/app/views/dashboard/Analytics.jsx",
        ],
        &[("jsconfig.json", base_url("src"))],
    );
    assert_eq!(
        resolve(
            "app/views/dashboard/Analytics",
            "src/app/routes.jsx",
            Language::Jsx,
            &ctx
        )
        .as_deref(),
        Some("src/app/views/dashboard/Analytics.jsx")
    );
}

#[test]
fn uses_the_importing_apps_base_url_not_another_apps() {
    let ctx = project(
        &[
            "vite/src/views/Page.jsx",
            "vite/src/utils/format.js",
            "remix/app/routes/index.jsx",
            "remix/app/utils/format.js",
        ],
        &[
            ("vite/tsconfig.json", base_url("src")),
            ("remix/tsconfig.json", base_url("app")),
        ],
    );
    assert_eq!(
        resolve(
            "utils/format",
            "vite/src/views/Page.jsx",
            Language::Jsx,
            &ctx
        )
        .as_deref(),
        Some("vite/src/utils/format.js")
    );
    assert_eq!(
        resolve(
            "utils/format",
            "remix/app/routes/index.jsx",
            Language::Jsx,
            &ctx
        )
        .as_deref(),
        Some("remix/app/utils/format.js")
    );
}

#[test]
fn never_binds_a_declared_package_to_a_same_named_project_folder() {
    let files = ["src/hooks/useSearch.js", "src/lodash/index.js"];
    let declared = project(
        &files,
        &[
            ("jsconfig.json", base_url("src")),
            ("package.json", json!({"dependencies": {"lodash": "4"}})),
        ],
    );
    let from = "src/hooks/useSearch.js";
    assert_eq!(
        resolve("lodash", from, Language::Javascript, &declared),
        None
    );
    // Only the declaration keeps it out: the same folder is the project's when nothing declares `lodash`.
    let undeclared = project(&files, &[("jsconfig.json", base_url("src"))]);
    assert_eq!(
        resolve("lodash", from, Language::Javascript, &undeclared).as_deref(),
        Some("src/lodash/index.js")
    );
}

#[test]
fn lets_a_declared_package_reach_a_declaration_file_the_project_keeps_for_it() {
    let ctx = project(
        &[
            "src/scenes/Page.tsx",
            "src/typings/legacy-widgets.d.ts",
            "src/axios/index.ts",
        ],
        &[
            (
                "tsconfig.json",
                json!({"compilerOptions": {"baseUrl": "src", "paths": {"*": ["./typings/*"]}}}),
            ),
            (
                "package.json",
                json!({"dependencies": {"legacy-widgets": "1", "axios": "1"}}),
            ),
        ],
    );
    let from = "src/scenes/Page.tsx";
    assert_eq!(
        resolve("legacy-widgets", from, Language::Tsx, &ctx).as_deref(),
        Some("src/typings/legacy-widgets.d.ts")
    );
    // `baseUrl` reads `src/axios/index.ts`, the app's own wrapper: the package stays the package.
    assert_eq!(resolve("axios", from, Language::Tsx, &ctx), None);
}

#[test]
fn leaves_a_specifier_that_names_no_project_file_unresolved() {
    let ctx = project(&["src/App.jsx"], &[("jsconfig.json", base_url("src"))]);
    assert_eq!(resolve("react", "src/App.jsx", Language::Jsx, &ctx), None);
    assert_eq!(
        resolve("virtual:pwa-register", "src/App.jsx", Language::Jsx, &ctx),
        None
    );
}

#[test]
fn binds_only_a_file_the_index_holds_not_a_folder_or_node_modules_on_disk() {
    let mut ctx = project(
        &["src/App.jsx"],
        &[(
            "jsconfig.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"*": ["src/*", "node_modules/*"]}}}),
        )],
    );
    ctx.add_disk_file("node_modules/history/index.js", "");
    ctx.add_disk_file("src/assets/logo.svg", "");
    assert_eq!(resolve("assets", "src/App.jsx", Language::Jsx, &ctx), None);
    assert_eq!(resolve("history", "src/App.jsx", Language::Jsx, &ctx), None);
}

#[test]
fn does_not_read_bare_specifiers_from_a_config_with_paths_but_no_base_url() {
    let ctx = project(
        &[
            "src/App.jsx",
            "components/Button.jsx",
            "src/components/Button.jsx",
        ],
        &[(
            "jsconfig.json",
            json!({"compilerOptions": {"paths": {"@/*": ["./src/*"]}}}),
        )],
    );
    assert_eq!(
        resolve("components/Button", "src/App.jsx", Language::Jsx, &ctx),
        None
    );
    assert_eq!(
        resolve("@/components/Button", "src/App.jsx", Language::Jsx, &ctx).as_deref(),
        Some("src/components/Button.jsx")
    );
}

#[test]
fn maps_a_rooted_specifier_through_paths_as_tsc_does() {
    let from = "bigbluebutton-html5/imports/ui/components/button/styles.js";
    let ctx = project(
        &[
            from,
            "bigbluebutton-html5/imports/ui/components/common/icon/component.jsx",
        ],
        &[(
            "bigbluebutton-html5/jsconfig.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"/*": ["*"]}}}),
        )],
    );
    assert_eq!(
        resolve(
            "/imports/ui/components/common/icon/component",
            from,
            Language::Javascript,
            &ctx
        )
        .as_deref(),
        Some("bigbluebutton-html5/imports/ui/components/common/icon/component.jsx")
    );
}

#[test]
fn never_reads_a_rooted_specifier_from_base_url_and_leaves_a_protocol_relative_one_alone() {
    let ctx = project(
        &[
            "app/main.js",
            "app/imports/ui/icon.js",
            "app/cdn.example.com/lib.js",
        ],
        &[("app/jsconfig.json", base_url("."))],
    );
    assert_eq!(
        resolve(
            "/imports/ui/icon",
            "app/main.js",
            Language::Javascript,
            &ctx
        ),
        None
    );
    assert_eq!(
        resolve(
            "//cdn.example.com/lib",
            "app/main.js",
            Language::Javascript,
            &ctx
        ),
        None
    );
}

#[test]
fn conventional_aliases_and_direct_paths_resolve_without_a_config() {
    let ctx = project(&["src/utils/x.ts", "app/y.ts", "src/main.ts"], &[]);
    let ts = Language::Typescript;
    assert_eq!(
        resolve("@/utils/x", "src/main.ts", ts, &ctx).as_deref(),
        Some("src/utils/x.ts")
    );
    // `@app/y` reads as a scoped package, like any `@scope/name`: the `@app/` convention needs an alias to be reached.
    assert_eq!(resolve("@app/y", "src/main.ts", ts, &ctx), None);
    assert_eq!(
        resolve("src/utils/x", "src/main.ts", ts, &ctx).as_deref(),
        Some("src/utils/x.ts")
    );
}

#[test]
fn a_package_stays_external_and_a_built_in_stays_external() {
    let ctx = project(&["src/main.ts", "src/react.ts", "src/fs.ts"], &[]);
    assert_eq!(
        resolve("react", "src/main.ts", Language::Typescript, &ctx),
        None
    );
    assert_eq!(
        resolve("fs", "src/main.ts", Language::Typescript, &ctx),
        None
    );
}

#[test]
fn a_workspace_member_resolves_to_its_entry_then_its_directory() {
    let ctx = project(
        &[
            "packages/ui/src/index.ts",
            "packages/ui/src/widgets/index.ts",
            "apps/web/main.ts",
        ],
        &[
            ("package.json", json!({"workspaces": ["packages/*"]})),
            (
                "packages/ui/package.json",
                json!({"name": "@acme/ui", "main": "./src/index.ts"}),
            ),
        ],
    );
    let from = "apps/web/main.ts";
    assert_eq!(
        resolve("@acme/ui", from, Language::Typescript, &ctx).as_deref(),
        Some("packages/ui/src/index.ts")
    );
}

// import-resolver.ts:471-480: the include directories are searched only after the aliased reading finds nothing.
#[test]
fn a_c_include_from_the_root_wins_over_an_include_directory() {
    let ctx = project(&["app/main.c", "util.h", "include/util.h"], &[]);
    assert_eq!(resolve("util.h", "app/main.c", Language::C, &ctx).as_deref(), Some("util.h"));
}
