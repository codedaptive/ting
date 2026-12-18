// codechi:test rit
//! Port of tsconfig-extends-aliases.test.ts: `paths` and `baseUrl` through `extends` chains, and a baseUrl alone.

use serde_json::json;

use super::{alias_and_base_url_candidates, apply_aliases, load_project_aliases};
use crate::test_support::disk_context;

mod integration {
    use super::*;
    use crate::context::ResolutionContext;
    use crate::test_support::DiskFake;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use ::shared::Node;

    struct DiskContext {
        dir: PathBuf,
        root: PathBuf,
        empty: DiskFake,
    }

    impl DiskContext {
        fn new(base: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "tessera-alias-reentry-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&dir).unwrap();
            let root = dir.join("repo");
            std::fs::create_dir(&root).unwrap();
            std::fs::create_dir(dir.join("shared")).unwrap();
            std::fs::write(root.join("tsconfig.json"), r#"{"extends":"../shared/base.json"}"#).unwrap();
            std::fs::write(dir.join("shared/base.json"), base).unwrap();
            Self { empty: DiskFake::new(root.to_str().unwrap(), &[], &[]), dir, root }
        }
    }

    impl Drop for DiskContext {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.dir).unwrap();
        }
    }

    impl ResolutionContext for DiskContext {
        fn get_nodes_in_file(&self, path: &str) -> Vec<Node> { self.empty.get_nodes_in_file(path) }
        fn get_nodes_by_name(&self, name: &str) -> Vec<Node> { self.empty.get_nodes_by_name(name) }
        fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> { self.empty.get_nodes_by_qualified_name(name) }
        fn get_node_by_id(&self, id: &str) -> Option<Node> { self.empty.get_node_by_id(id) }
        fn get_all_files(&self) -> Vec<String> { self.empty.get_all_files() }
        fn is_indexed_file(&self, path: &str) -> bool { self.empty.is_indexed_file(path) }
        fn read_file(&self, path: &str) -> Option<String> { std::fs::read_to_string(self.root.join(path)).ok() }
        fn file_exists(&self, path: &str) -> bool {
            !crate::paths::escapes_root(path) && self.root.join(path).exists()
        }
        fn is_directory(&self, path: &str) -> bool { self.root.join(path).is_dir() }
        fn list_directories(&self, path: &str) -> Vec<String> { self.empty.list_directories(path) }
        fn get_supertype_nodes(&self, id: &str) -> Vec<Node> { self.empty.get_supertype_nodes(id) }
        fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> { self.empty.get_unresolved_supertype_names(id) }
        fn project_root(&self) -> Option<PathBuf> { Some(self.root.clone()) }
    }

    #[test]
    #[ignore = "wider than a unit test: writes real files on disk"]
    fn zit_outside_root_reentry_inherited_paths() {
        let ctx = DiskContext::new(r#"{"compilerOptions":{"baseUrl":"../repo","paths":{"@pkg/*":["packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(aliases.base_url, "../repo");
        assert_eq!(apply_aliases("@pkg/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    #[ignore = "wider than a unit test: writes real files on disk"]
    fn zit_outside_root_reentry_inherited_base_url() {
        let ctx = DiskContext::new(r#"{"compilerOptions":{"baseUrl":"../repo","paths":{"@pkg/*":["packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(alias_and_base_url_candidates("packages/b/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    #[ignore = "wider than a unit test: writes real files on disk"]
    fn zit_outside_root_reentry_paths_without_base_url() {
        let ctx = DiskContext::new(r#"{"compilerOptions":{"paths":{"@pkg/*":["../repo/packages/b/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert_eq!(aliases.base_url, "../shared");
        assert_eq!(apply_aliases("@pkg/logger", &aliases), ["packages/b/logger"]);
    }

    #[test]
    #[ignore = "wider than a unit test: writes real files on disk"]
    fn zit_outside_root_reentry_still_rejects_outside_paths_and_base_url() {
        let ctx = DiskContext::new(r#"{"compilerOptions":{"baseUrl":".","paths":{"@pkg/*":["../other/*"]}}}"#);
        let aliases = load_project_aliases(&ctx, "").unwrap();
        assert!(apply_aliases("@pkg/logger", &aliases).is_empty());
        assert!(alias_and_base_url_candidates("packages/b/logger", &aliases).is_empty());
    }
}

mod lexical_root_flow {
    use super::*;
    use crate::context::ResolutionContext;
    use crate::test_support::DiskFake;

    #[test]
    fn zut_parity_extends_absolute_base_inherits_paths() {
        // The fork resolves absolute extends paths outside the project (path-aliases.ts:159).
        let ctx = DiskFake::new("/w/p", &[
            ("tsconfig.json", r#"{"extends":"/w/base.json"}"#.into()),
            ("../base.json", r#"{"compilerOptions":{"paths":{"@shared/*":["lib/*"]}}}"#.into()),
        ], &[]);
        assert_eq!(
            load_project_aliases(&ctx, "").map(|aliases| aliases.patterns.into_iter()
                .map(|pattern| (pattern.prefix, pattern.replacements)).collect::<Vec<_>>()),
            Some(vec![("@shared/".to_string(), vec!["lib/*".to_string()])])
        );
    }

    #[test]
    fn zut_lexical_root_extends_outside_the_root_keeps_its_paths() {
        let ctx = DiskFake::new("/w/p", &[
            ("tsconfig.json", r#"{"extends":"../base.json"}"#.into()),
            ("../base.json", r#"{"compilerOptions":{"baseUrl":".","paths":{"@shared/*":["lib/*"]}}}"#.into()),
        ], &[]);
        assert!(!ctx.file_exists("../base.json"));
        assert_eq!(
            load_project_aliases(&ctx, "").map(|aliases| aliases.patterns.into_iter()
                .map(|pattern| (pattern.prefix, pattern.replacements)).collect::<Vec<_>>()),
            Some(vec![("@shared/".to_string(), vec!["lib/*".to_string()])])
        );
    }
}

fn file(path: &'static str, content: serde_json::Value) -> (&'static str, String) {
    (path, content.to_string())
}

#[test]
fn zut_picks_up_paths_from_an_extended_tsconfig_base_json_nx_layout() {
    let ctx = disk_context(&[
        file(
            "tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {
            "@scope/lib-name": ["libs/lib-name/src/index.ts"], "@scope/*": ["libs/*/src/index.ts"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"extends": "./tsconfig.base.json", "compilerOptions": {}}),
        ),
    ]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert_eq!(
        apply_aliases("@scope/lib-name", &aliases),
        ["libs/lib-name/src/index.ts"]
    );
    assert_eq!(
        apply_aliases("@scope/other", &aliases),
        ["libs/other/src/index.ts"]
    );
}

#[test]
fn zut_follows_a_multi_hop_chain_and_accepts_an_extensionless_relative_target() {
    let ctx = disk_context(&[
        file(
            "tsconfig.root.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@app/*": ["packages/*/src"]}}}),
        ),
        file("tsconfig.mid.json", json!({"extends": "./tsconfig.root"})),
        file("tsconfig.json", json!({"extends": "./tsconfig.mid.json"})),
    ]);
    assert_eq!(
        apply_aliases("@app/ui", &load_project_aliases(&ctx, "").unwrap()),
        ["packages/ui/src"]
    );
}

#[test]
fn zut_resolves_an_extends_package_specifier_through_node_modules() {
    let ctx = disk_context(&[
        file(
            "node_modules/@acme/tsconfig/tsconfig.json",
            json!({"compilerOptions": {"paths": {"@acme/*": ["../../../src/*"]}}}),
        ),
        file("tsconfig.json", json!({"extends": "@acme/tsconfig"})),
    ]);
    assert_eq!(
        apply_aliases("@acme/thing", &load_project_aliases(&ctx, "").unwrap()),
        ["src/thing"]
    );
}

#[test]
fn zut_resolves_inherited_paths_against_the_config_that_declared_them_not_the_root() {
    let ctx = disk_context(&[
        file(
            "config/tsconfig.base.json",
            json!({"compilerOptions": {"paths": {"~/*": ["src/*"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"extends": "./config/tsconfig.base.json"}),
        ),
    ]);
    assert_eq!(
        apply_aliases("~/foo", &load_project_aliases(&ctx, "").unwrap()),
        ["config/src/foo"]
    );
}

#[test]
fn zut_honours_an_inherited_base_url_relative_to_the_file_that_declared_it() {
    let ctx = disk_context(&[
        file(
            "config/tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": "..", "paths": {"~/*": ["src/*"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"extends": "./config/tsconfig.base.json"}),
        ),
    ]);
    assert_eq!(
        apply_aliases("~/foo", &load_project_aliases(&ctx, "").unwrap()),
        ["src/foo"]
    );
}

#[test]
fn zut_lets_the_nearest_config_override_inherited_paths_and_base_url() {
    let ctx = disk_context(&[
        file(
            "tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": "base-dir", "paths": {"@x/*": ["from-base/*"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"extends": "./tsconfig.base.json",
            "compilerOptions": {"baseUrl": "own-dir", "paths": {"@x/*": ["from-child/*"]}}}),
        ),
    ]);
    assert_eq!(
        apply_aliases("@x/y", &load_project_aliases(&ctx, "").unwrap()),
        ["own-dir/from-child/y"]
    );
}

#[test]
fn zut_terminates_on_a_cyclic_extends_chain_and_still_uses_what_it_reached() {
    let ctx = disk_context(&[
        file("tsconfig.json", json!({"extends": "./a.json"})),
        file(
            "a.json",
            json!({"extends": "./b.json", "compilerOptions": {"paths": {"@cycle/*": ["from-a/*"]}}}),
        ),
        file("b.json", json!({"extends": "./a.json"})),
    ]);
    assert_eq!(
        apply_aliases("@cycle/x", &load_project_aliases(&ctx, "").unwrap()),
        ["from-a/x"]
    );
}

#[test]
fn zut_falls_back_to_tsconfig_base_json_behind_a_solution_style_root_config() {
    let ctx = disk_context(&[
        file(
            "tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@scope/*": ["libs/*/src/index.ts"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"compileOnSave": false, "files": [], "include": [], "references": [{"path": "./libs/lib-name"}]}),
        ),
    ]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert_eq!(
        apply_aliases("@scope/lib-name", &aliases),
        ["libs/lib-name/src/index.ts"]
    );
}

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
fn zut_still_prefers_the_root_tsconfig_json_when_both_files_carry_paths() {
    let ctx = disk_context(&[
        file(
            "tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@x/*": ["from-base/*"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@x/*": ["from-root/*"]}}}),
        ),
    ]);
    assert_eq!(
        apply_aliases("@x/y", &load_project_aliases(&ctx, "").unwrap()),
        ["from-root/y"]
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
fn zut_loads_a_jsconfig_that_sets_only_base_url() {
    let ctx = disk_context(&[file(
        "jsconfig.json",
        json!({"compilerOptions": {"baseUrl": "src"}}),
    )]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert!(aliases.patterns.is_empty() && aliases.declares_base_url);
    assert_eq!(
        alias_and_base_url_candidates("layout/MainLayout", &aliases),
        ["src/layout/MainLayout"]
    );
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
fn zut_tries_the_most_specific_paths_pattern_before_base_url() {
    let ctx = disk_context(&[file(
        "tsconfig.json",
        json!({"compilerOptions": {"baseUrl": ".", "paths": {"shared/*": ["libs/shared/src/*"]}}}),
    )]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert_eq!(
        alias_and_base_url_candidates("shared/date", &aliases),
        ["libs/shared/src/date", "shared/date"]
    );
    assert_eq!(
        alias_and_base_url_candidates("components/Button", &aliases),
        ["components/Button"]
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
fn zut_a_config_with_comments_and_trailing_commas_loads() {
    let text = "{\n // aliases\n \"compilerOptions\": { \"baseUrl\": \".\", \"paths\": { \"@/*\": [\"src/*\",], }, },\n}";
    let ctx = disk_context(&[("tsconfig.json", text.to_string())]);
    assert_eq!(
        apply_aliases("@/a", &load_project_aliases(&ctx, "").unwrap()),
        ["src/a"]
    );
}

#[test]
fn zut_a_config_in_a_subdirectory_is_rooted_there() {
    let ctx = disk_context(&[file(
        "apps/web/tsconfig.json",
        json!({"compilerOptions": {"paths": {"@/*": ["./src/*"]}}}),
    )]);
    let aliases = load_project_aliases(&ctx, "apps/web").unwrap();
    assert_eq!(aliases.base_url, "apps/web");
    assert_eq!(apply_aliases("@/a", &aliases), ["apps/web/src/a"]);
}

#[test]
fn zut_equal_specificity_patterns_keep_the_order_the_config_declares_them_in() {
    // written as text: a json! object would sort its keys
    let text = r#"{"compilerOptions": {"baseUrl": ".", "paths": {"@x/*/index": ["widgets/*/index"], "@x/*": ["lib/*"]}}}"#;
    let ctx = disk_context(&[("tsconfig.json", text.to_string())]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert_eq!(aliases.patterns[0].suffix, "/index");
    assert_eq!(aliases.patterns[1].suffix, "");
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
