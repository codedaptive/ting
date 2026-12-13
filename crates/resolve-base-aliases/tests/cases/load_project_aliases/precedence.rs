use super::*;

#[test]
fn zut_falls_back_to_tsconfig_base_json_when_no_root_tsconfig_exists() {
    let ctx = disk_context(&[file(
        "tsconfig.base.json",
        json!({"compilerOptions": {"baseUrl": ".", "paths": {"@scope/*": ["libs/*/src/index.ts"]}}}),
    )]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert_eq!(
        apply_aliases("@scope/lib-name", &aliases),
        ["libs/lib-name/src/index.ts"]
    );
}

#[test]
fn zut_still_returns_none_when_nothing_in_the_chain_declares_paths() {
    let ctx = disk_context(&[
        file(
            "tsconfig.base.json",
            json!({"compilerOptions": {"strict": true}}),
        ),
        file("tsconfig.json", json!({"extends": "./tsconfig.base.json"})),
    ]);
    assert!(load_project_aliases(&ctx, "").is_none());
}

#[test]
fn zut_takes_a_base_url_inherited_through_extends_relative_to_the_file_that_set_it() {
    let ctx = disk_context(&[
        file(
            "config/tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": "../src"}}),
        ),
        file(
            "tsconfig.json",
            json!({"extends": "./config/tsconfig.base.json"}),
        ),
    ]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert!(aliases.declares_base_url);
    assert_eq!(
        alias_and_base_url_candidates("utils/format", &aliases),
        ["src/utils/format"]
    );
}

#[test]
fn zut_reads_a_catch_all_pattern_without_a_base_url_but_nothing_else_from_the_config_directory() {
    let ctx = disk_context(&[file(
        "jsconfig.json",
        json!({"compilerOptions": {"paths": {"*": ["./src/*"]}}}),
    )]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert!(!aliases.declares_base_url);
    assert_eq!(
        alias_and_base_url_candidates("pages/auth/Register", &aliases),
        ["src/pages/auth/Register"]
    );
    let ctx = disk_context(&[file(
        "jsconfig.json",
        json!({"compilerOptions": {"paths": {"@/*": ["./src/*"]}}}),
    )]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert!(alias_and_base_url_candidates("pages/auth/Register", &aliases).is_empty());
}

#[test]
fn zut_drops_a_candidate_that_leaves_the_project() {
    let ctx = disk_context(&[file(
        "jsconfig.json",
        json!({"compilerOptions": {"baseUrl": "src"}}),
    )]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert!(alias_and_base_url_candidates("../../outside/x", &aliases).is_empty());
}

#[test]
fn zut_a_more_specific_prefix_and_a_literal_pattern_sort_first() {
    let text = r#"{"compilerOptions": {"baseUrl": ".", "paths": {"*": ["a/*"], "@app/*": ["b/*"], "@app/x": ["c"]}}}"#;
    let ctx = disk_context(&[("tsconfig.json", text.to_string())]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    let order: Vec<(&str, bool)> = aliases
        .patterns
        .iter()
        .map(|p| (p.prefix.as_str(), p.has_wildcard))
        .collect();
    assert_eq!(order, [("@app/x", false), ("@app/", true), ("", true)]);
}
