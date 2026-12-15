//! The scope rules every enumeration path shares: `build` folders below `src/` (the fork's
//! `__tests__/src-build-folders.test.ts`), JVM packages named `build` (#1642 in `extraction.test.ts`), the project's
//! `include` and `exclude` lists (`include-config.test.ts`, `exclude-config.test.ts`) and Android resources
//! (`android-res-exclusion.test.ts`).

use std::path::Path;

use ::source_files_ignore::build_default_ignore;
use ::source_files::build_scope_ignore;
use ::shared_model::ScanConfig;

use crate::discovery_support::{git, make_repo, scan, temp_tree, write};

/// Builds the tree, in one of the fork's three modes: no git, git with nothing tracked, or everything force-added.
fn tree(root: &Path, files: &[&str], mode: &str) {
    for rel in files {
        write(root, rel, "export const x = 1;\n");
    }
    if mode != "filesystem" {
        git(root, &["init", "-q"]);
        if mode == "tracked" {
            git(root, &["add", "-f", "."]);
        }
    }
}

/// Every file of `sources` is in scope, reachable folder by folder, and scanned; every file of `ignored` is out.
fn check(root: &Path, sources: &[String], ignored: &[String]) {
    let defaults = build_default_ignore(root);
    let scope = build_scope_ignore(root, &ScanConfig::default(), None);
    let files = scan(root, &ScanConfig::default());
    for rel in sources {
        assert!(!defaults.ignores(rel) && !scope.ignores(rel), "{rel}");
        let parts: Vec<&str> = rel.split('/').collect();
        for i in 1..parts.len() {
            assert!(!scope.ignores(&format!("{}/", parts[..i].join("/"))), "{rel} at {i}");
        }
        assert!(files.contains(rel), "{rel} not scanned");
    }
    for rel in ignored {
        assert!(defaults.ignores(rel) && scope.ignores(rel), "{rel}");
        assert!(!files.contains(rel), "{rel} scanned");
    }
}

const SRC_BUILD_SOURCES: [&str; 14] = [
    "src/build/constants.ts", "src/build/legacy/build_page/build_page.tsx", "src/build/nested/build/deep.ts",
    "web/src/Build/upper_case.ts", "packages/app/src/core/build/runner.mts", "packages/app/src/core/build/loader.cts",
    "src/views/tool/build/index.vue", "src/routes/build/+page.svelte", "src/pages/build/BuildPage.jsx",
    "src/content/build/Card.astro", "src/go/build/build.go", "tools/src/Build/BuildManager.cs",
    "crates/cli/src/build/mod.rs", "src/main/java/com/acme/build/Script.js",
];
const SRC_BUILD_IGNORED: [&str; 21] = [
    "src/build/bundle.js", "src/build/chunk.mjs", "src/build/legacy.cjs", "src/build/types/index.d.ts",
    "src/build/types/module.d.mts", "src/build/routes.yml", "src/client/build/static/js/main.4f3a2b1c.js",
    "src/main/resources/static/build/bundle.js", "src/main/resources/build/Generated.java",
    "src/build/lib/app/main.py", "src/build/CMakeFiles/feature_tests.c", "src/build/CMakeFiles/feature_tests.cxx",
    "src/build/routes.php", "src/build/node_modules/pkg/index.ts", "src/build/dist/index.ts", "src/build/vendor/lib.ts",
    "build/index.ts", "build/static/js/main.4f3a2b1c.js", "packages/app/build/index.ts", "tools/build/release.ts",
    "module/build/src/test/java/build/Generated.java",
];

#[test]
fn a_build_folder_below_src_keeps_hand_written_source_only() {
    for mode in ["filesystem", "untracked", "tracked"] {
        let t = temp_tree(&format!("src-build-{mode}"));
        tree(&t.root, &[&SRC_BUILD_SOURCES[..], &SRC_BUILD_IGNORED[..]].concat(), mode);
        let own = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        check(&t.root, &own(&SRC_BUILD_SOURCES), &own(&SRC_BUILD_IGNORED));
    }
}

#[test]
fn jvm_packages_named_build_keep_every_file() {
    let mut sources = Vec::new();
    for prefix in ["", "module/"] {
        for set in ["main", "test"] {
            sources.push(format!("{prefix}src/{set}/java/com/acme/build/RealtimePlusService.java"));
            sources.push(format!("{prefix}src/{set}/java/build/nested/build/Example.java"));
        }
        sources.push(format!("{prefix}src/androidTest/java/com/acme/build/DeviceProbe.java"));
        sources.push(format!("{prefix}src/main/kotlin/com/acme/build/KotlinProbe.kt"));
        sources.push(format!("{prefix}src/test/scala/com/acme/build/ScalaProbe.scala"));
    }
    let mut ignored: Vec<String> = ["build/generated/Generated.java", "module/build/generated/Generated.java",
        "build/src/main/java/com/build/Generated.java", "src/main/resources/build/Generated.java",
        "node_modules/pkg/src/main/java/com/build/Generated.java", "target/src/test/java/com/build/Generated.java"]
        .map(String::from).to_vec();
    for prefix in ["src/main/java/com/build/", "module/src/test/java/build/"] {
        for tail in ["node_modules/pkg/a.js", "target/A.java", "target/build/A.java", "dist/A.java", "vendor/A.java",
            "cmake-build-debug/A.java", "res/layout/A.xml"] {
            ignored.push(format!("{prefix}{tail}"));
        }
    }
    for mode in ["filesystem", "untracked", "tracked"] {
        let t = temp_tree(&format!("jvm-{mode}"));
        let all: Vec<&str> = sources.iter().chain(&ignored).map(String::as_str).collect();
        tree(&t.root, &all, mode);
        check(&t.root, &sources, &ignored);
    }
}

#[test]
fn the_projects_own_rules_come_first() {
    let files = ["src/build/page.tsx", "src/build/bundle.js", "src/build/legacy/helper.js", "src/build/node_modules/pkg/index.js"];
    let scope = |gitignore: &str, config: ScanConfig| {
        let t = temp_tree("own-rules");
        tree(&t.root, &files, "untracked");
        write(&t.root, ".gitignore", gitignore);
        (build_scope_ignore(&t.root, &config, None), t)
    };
    assert!(scope("build/\n", ScanConfig::default()).0.ignores("src/build/page.tsx"));
    let excluded = ScanConfig { exclude: vec!["src/build/".into()], ..Default::default() };
    assert!(scope("", excluded).0.ignores("src/build/page.tsx"));
    let (opted, _t) = scope("!src/build/\n", ScanConfig::default());
    assert!(!opted.ignores("src/build/bundle.js") && !opted.ignores("src/build/legacy/helper.js"));
    assert!(opted.ignores("src/build/node_modules/pkg/index.js"));
    let (legacy, _t2) = scope("!src/build/legacy/\n", ScanConfig::default());
    assert!(!legacy.ignores("src/build/legacy/helper.js") && legacy.ignores("src/build/bundle.js"));
    assert!(!scope("!src/build/bundle.js\n", ScanConfig::default()).0.ignores("src/build/bundle.js"));
    let t = temp_tree("own-rules-walk");
    tree(&t.root, &files, "filesystem");
    assert_eq!(scan(&t.root, &ScanConfig::default()), ["src/build/page.tsx"]);
}

mod overrides;
