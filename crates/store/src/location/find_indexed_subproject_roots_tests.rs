// codechi:test zit
use super::{database_path, find_indexed_subproject_roots, SubprojectScanOptions};
use crate::test_dir::TestDir;
use crate::Store;
use std::fs;
use std::path::{Path, PathBuf};

// These tests build real indexes and scan through is_initialized_in with the CCTING_DIR folder.
mod integration {
    use super::*;

    fn index(dir: &Path) {
        fs::create_dir_all(dir).unwrap();
        drop(Store::open_writer(&database_path(dir)).unwrap());
    }

    fn relative_roots(root: &Path, home: &Path, options: SubprojectScanOptions) -> Vec<PathBuf> {
        let mut found: Vec<_> = find_indexed_subproject_roots(root, Some(home), options)
            .into_iter()
            .map(|path| path.strip_prefix(root).unwrap().to_path_buf())
            .collect();
        found.sort();
        found
    }

    #[test]
    fn zit_finds_nested_projects_and_skips_node_modules_and_git() {
        let root = TestDir::new("subprojects");
        let home = TestDir::new("subprojects-home");
        for path in ["packages/api", "services/auth", "node_modules/dep", ".git/x"] {
            index(&root.join(path));
        }
        assert_eq!(
            relative_roots(root.path(), home.path(), SubprojectScanOptions::default()),
            vec![PathBuf::from("packages/api"), PathBuf::from("services/auth")]
        );
    }

    #[test]
    fn zit_does_not_descend_into_an_indexed_project() {
        let root = TestDir::new("subprojects-nested-index");
        let home = TestDir::new("subprojects-nested-home");
        index(&root.join("packages/api"));
        index(&root.join("packages/api/submodule"));
        assert_eq!(
            find_indexed_subproject_roots(root.path(), Some(home.path()), SubprojectScanOptions::default()),
            vec![root.join("packages/api")]
        );
    }

    #[test]
    fn zit_depth_bound_excludes_deeper_indexes_and_includes_boundary() {
        let root = TestDir::new("subprojects-depth");
        let home = TestDir::new("subprojects-depth-home");
        index(&root.join("a/b/c/d/e/deep"));
        let options = SubprojectScanOptions { max_depth: 2, ..Default::default() };
        assert_eq!(relative_roots(root.path(), home.path(), options), Vec::<PathBuf>::new());
        index(&root.join("packages/api"));
        assert_eq!(relative_roots(root.path(), home.path(), options), vec![PathBuf::from("packages/api")]);
    }

    #[test]
    fn zit_home_and_parent_of_home_are_refused_even_with_manifests() {
        for (parent_of_home, manifest, children) in [
            (false, "package.json", 1),
            (false, "package.json", 2),
            (false, "WORKSPACE", 1),
            (true, "package.json", 1),
        ] {
            let root = TestDir::new("subprojects-sensitive");
            let unrelated_home = TestDir::new("subprojects-unrelated-home");
            let home = if parent_of_home { root.join("user") } else { root.path().to_path_buf() };
            fs::create_dir_all(&home).unwrap();
            if manifest == "WORKSPACE" {
                fs::create_dir(root.join(manifest)).unwrap();
            } else {
                fs::write(root.join(manifest), b"{}").unwrap();
            }
            index(&root.join("packages/api"));
            let mut expected = vec![PathBuf::from("packages/api")];
            if children == 2 {
                index(&root.join("packages/web"));
                expected.push(PathBuf::from("packages/web"));
            }
            assert_eq!(
                find_indexed_subproject_roots(root.path(), Some(&home), SubprojectScanOptions::default()),
                Vec::<PathBuf>::new()
            );
            assert_eq!(relative_roots(root.path(), unrelated_home.path(), SubprojectScanOptions::default()), expected);
        }
    }

    #[test]
    fn zit_skips_every_excluded_directory_and_other_hidden_names() {
        let root = TestDir::new("subprojects-skip");
        let home = TestDir::new("subprojects-skip-home");
        for name in [
            "node_modules", ".git", ".svn", ".hg", "dist", "build", "out", "target",
            "vendor", "bin", "obj", ".next", ".nuxt", ".svelte-kit", ".cache", "coverage",
            ".venv", "venv", "__pycache__", ".turbo", ".idea", ".vscode", "tmp", "temp", ".other",
        ] {
            index(&root.join(&format!("{name}/project")));
        }
        index(&root.join("visible/project"));
        assert_eq!(
            relative_roots(root.path(), home.path(), SubprojectScanOptions::default()),
            vec![PathBuf::from("visible/project")]
        );
    }

    #[test]
    fn zit_max_limits_the_number_of_results() {
        let root = TestDir::new("subprojects-max");
        let home = TestDir::new("subprojects-max-home");
        index(&root.join("api"));
        index(&root.join("web"));
        let options = SubprojectScanOptions { max: 1, ..Default::default() };
        let found = relative_roots(root.path(), home.path(), options);
        assert_eq!(found.len(), 1);
        assert!(found[0] == PathBuf::from("api") || found[0] == PathBuf::from("web"));
        let options = SubprojectScanOptions { max: 0, ..Default::default() };
        assert!(relative_roots(root.path(), home.path(), options).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn zit_does_not_follow_directory_symlinks() {
        let root = TestDir::new("subprojects-symlink");
        let home = TestDir::new("subprojects-symlink-home");
        let outside = TestDir::new("subprojects-symlink-target");
        index(&outside.join("project"));
        std::os::unix::fs::symlink(outside.path(), root.join("link")).unwrap();
        index(&root.join("actual"));
        assert_eq!(
            relative_roots(root.path(), home.path(), SubprojectScanOptions::default()),
            vec![PathBuf::from("actual")]
        );
    }

    #[test]
    fn zit_missing_directory_is_skipped() {
        let root = TestDir::new("subprojects-missing");
        let home = TestDir::new("subprojects-missing-home");
        assert!(find_indexed_subproject_roots(
            &root.join("missing"), Some(home.path()), SubprojectScanOptions::default()
        ).is_empty());
    }
}
