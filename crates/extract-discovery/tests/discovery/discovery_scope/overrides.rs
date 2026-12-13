use super::*;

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
        for rel in ["app/main.ts", "Tools/gen.py", "Tools/secret/drop.py", "Local/ts/nested/b.ts", "node_modules/pkg/index.js"] {
            write(&t.root, rel, "x");
        }
        write(&t.root, ".gitignore", "Tools/\nLocal/\n");
        if git_mode {
            make_repo(&t.root);
        }
        assert_eq!(scan(&t.root, &ScanConfig::default()), ["app/main.ts"]);
        let config = ScanConfig {
            include: vec!["Tools/".into(), "Local/**".into(), "node_modules/".into()],
            exclude: vec!["Tools/secret/".into()],
            ..Default::default()
        };
        assert_eq!(scan(&t.root, &config), ["Local/ts/nested/b.ts", "Tools/gen.py", "app/main.ts"]);
        let scope = build_scope_ignore(&t.root, &config, None);
        assert!(!scope.ignores("Tools/gen.py") && !scope.ignores("Tools/") && scope.ignores("Tools/secret/drop.py"));
    }
}

#[test]
fn exclude_keeps_a_tracked_folder_out_on_both_paths() {
    for git_mode in [true, false] {
        let t = temp_tree("exclude");
        for rel in ["src/app.ts", "static/theme/a.js", "deep/x/gen/b.ts"] {
            write(&t.root, rel, "x");
        }
        if git_mode {
            make_repo(&t.root);
        }
        let config = ScanConfig { exclude: vec!["static/".into(), "**/gen/".into()], ..Default::default() };
        assert_eq!(scan(&t.root, &config), ["src/app.ts"]);
        assert_eq!(scan(&t.root, &ScanConfig::default()), ["deep/x/gen/b.ts", "src/app.ts", "static/theme/a.js"]);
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
