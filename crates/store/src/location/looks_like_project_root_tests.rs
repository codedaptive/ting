// codechi:test zit
use super::looks_like_project_root;
use crate::test_dir::TestDir;
use std::fs;

// These tests write to a real TestDir.
mod integration {
    use super::*;

    #[test]
    fn zit_each_workspace_manifest_file_marks_a_root() {
        for manifest in [
            "package.json", "pnpm-workspace.yaml", "lerna.json", "nx.json", "turbo.json",
            "go.work", "go.mod", "Cargo.toml", "pom.xml", "build.gradle", "build.gradle.kts",
            "settings.gradle", "pyproject.toml", "composer.json", "Gemfile", "rush.json",
            "WORKSPACE", "WORKSPACE.bazel",
        ] {
            let root = TestDir::new("workspace-manifest");
            fs::write(root.join(manifest), b"").unwrap();
            assert!(looks_like_project_root(root.path()), "{manifest}");
        }
    }

    #[test]
    fn zit_manifest_directory_marks_a_root() {
        let root = TestDir::new("workspace-directory");
        fs::create_dir(root.join("WORKSPACE")).unwrap();
        assert!(looks_like_project_root(root.path()));
    }

    #[test]
    fn zit_unrelated_file_does_not_mark_a_root() {
        let root = TestDir::new("no-workspace-manifest");
        fs::write(root.join("README.md"), b"hello").unwrap();
        assert!(!looks_like_project_root(root.path()));
    }
}
