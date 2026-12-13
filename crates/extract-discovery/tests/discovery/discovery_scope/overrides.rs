use super::*;
use crate::project_config_support::write_json;
use serde_json::json;
use source_files::load_scan_config;

#[test]
fn explicit_rules_can_exclude_a_jvm_package_named_build() {
    let source = "src/main/java/com/acme/build/Hidden.java";
    for (file, body) in [(".gitignore", "build/\n"), ("src/main/java/.gitignore", "build/\n")] {
        let t = temp_tree("jvm-explicit");
        tree(&t.root, &[source], "untracked");
        write(&t.root, file, body);
        assert!(build_scope_ignore(&t.root, &ScanConfig::default(), None).ignores(source), "{file}");
        assert!(!scan(&t.root, &ScanConfig::default()).contains(&source.to_string()), "{file}");
    }
    let t = temp_tree("jvm-exclude");
    tree(&t.root, &[source], "untracked");
    let config = ScanConfig { exclude: vec!["src/main/java/**/build/".into()], ..Default::default() };
    assert!(build_scope_ignore(&t.root, &config, None).ignores(source));
    assert!(!scan(&t.root, &config).contains(&source.to_string()));
}

#[test]
fn include_forces_gitignored_source_in_and_exclude_wins() {
    for git_mode in [true, false] {
        let t = temp_tree("include");
        for rel in ["app/main.ts", "Tools/gen.py", "Tools/secret/drop.py", "Local/ts/nested/b.ts", "Other/x.py", "node_modules/pkg/index.js"] {
            write(&t.root, rel, "x");
        }
        write(&t.root, ".gitignore", "Tools/\nLocal/\nOther/\n");
        if git_mode {
            make_repo(&t.root);
        }
        let before = load_scan_config(&t.root);
        assert_eq!(scan(&t.root, &before), ["app/main.ts"]);
        let scope = build_scope_ignore(&t.root, &before, None);
        assert!(scope.ignores("Tools/gen.py") && scope.ignores("Tools/"));

        write_json(&t.root, &json!({
            "include": ["  Tools/  ", "", 42, "Local/**", "node_modules/"],
            "exclude": [" Tools/secret/ "],
        }));
        let config = load_scan_config(&t.root);
        assert_eq!(scan(&t.root, &config), ["Local/ts/nested/b.ts", "Tools/gen.py", "app/main.ts"]);
        let scope = build_scope_ignore(&t.root, &config, None);
        assert!(scope.ignores("Other/") && scope.ignores("Other/x.py"));
        assert!(!scope.ignores("Tools/gen.py") && !scope.ignores("Tools/") && scope.ignores("Tools/secret/drop.py"));
    }
}

#[test]
fn exclude_keeps_a_tracked_folder_out_on_both_paths() {
    for git_mode in [true, false] {
        let t = temp_tree("exclude");
        for rel in ["src/app.ts", "static/theme/a.js", "deep/x/gen/b.ts", "packages/y/auto/lib.js"] {
            write(&t.root, rel, "x");
        }
        if git_mode {
            make_repo(&t.root);
        }
        assert_eq!(scan(&t.root, &load_scan_config(&t.root)), ["deep/x/gen/b.ts", "packages/y/auto/lib.js", "src/app.ts", "static/theme/a.js"]);
        write_json(&t.root, &json!({"exclude": ["static/", "**/gen/", "**/auto/**"]}));
        let config = load_scan_config(&t.root);
        assert_eq!(scan(&t.root, &config), ["src/app.ts"]);
    }
}

#[test]
fn android_resource_folders_are_out_and_res_raw_is_kept() {
    let t = temp_tree("android");
    let files = ["app/src/main/res/layout/activity_main.xml", "app/src/main/res/values/strings.xml",
        "app/src/main/res/values-es/strings.xml", "app/src/main/res/drawable/ic_foo.xml",
        "app/src/main/res/menu/main_menu.xml", "app/src/main/java/com/example/Main.java",
        "src/main/resources/FooMapper.xml", "pom.xml", "app/src/main/res/raw/payload.xml"];
    tree(&t.root, &files, "filesystem");
    assert_eq!(
        scan(&t.root, &ScanConfig::default()),
        ["app/src/main/java/com/example/Main.java", "app/src/main/res/raw/payload.xml", "pom.xml", "src/main/resources/FooMapper.xml"]
    );
}

#[test]
fn an_excluded_subtree_under_an_included_folder_stays_out() {
    let t = temp_tree("include-scan-prune");
    let root = &t.root;
    for rel in ["src/app.ts", "src/util.ts", "third_party/lib/a.ts", "third_party/lib/nested/b.ts"] {
        write(root, &format!("Local/frontend/{rel}"), "x");
    }
    write(root, ".gitignore", "Local/\n");
    make_repo(root);
    write_json(root, &json!({"include": ["Local/frontend/"], "exclude": ["Local/frontend/third_party/"]}));
    assert_eq!(scan(root, &load_scan_config(root)), ["Local/frontend/src/app.ts", "Local/frontend/src/util.ts"]);
}
