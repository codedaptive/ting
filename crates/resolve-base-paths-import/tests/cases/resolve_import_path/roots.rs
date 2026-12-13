use super::*;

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
