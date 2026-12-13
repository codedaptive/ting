use super::*;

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
