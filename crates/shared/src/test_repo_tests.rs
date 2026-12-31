// codechi:test zit
//! Real-git checks for test repository isolation from global excludes.

mod integration {
    use crate::test_repo::{init_repo, TempDir};
    use ccvcslib::{GitVcs, Vcs};
    use std::{fs, path::Path, process::Command};

    #[test]
    fn zit_a_global_excludes_file_does_not_hide_files_in_a_test_repo() {
        let tmp = TempDir::new("global-excludes");
        let repo = init_repo(&tmp.join("repo"));
        let excludes = tmp.join("global-ignore");
        fs::write(&excludes, "*.log\n").unwrap();
        let config = tmp.join("global-config");
        fs::write(
            &config,
            format!("[core]\n\texcludesFile = {}\n", excludes.display()),
        )
        .unwrap();
        fs::write(repo.join("x.log"), "log\n").unwrap();

        let output = Command::new("git")
            .args(["ls-files", "--others", "--exclude-standard"])
            .current_dir(&repo)
            .env("GIT_CONFIG_GLOBAL", &config)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .any(|line| line == "x.log"));
    }

    #[test]
    fn zit_vcs_reads_the_repo_local_excludes_file() {
        let tmp = TempDir::new("local-excludes");
        let repo = init_repo(&tmp.join("repo"));
        let paths = GitVcs::default().ignore_rule_files(&repo).unwrap();
        let output = Command::new("git")
            .args(["config", "--local", "--get", "core.excludesFile"])
            .current_dir(&repo)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "repo-local core.excludesFile must be set"
        );
        let configured = String::from_utf8(output.stdout).unwrap();
        let configured = Path::new(configured.trim());
        assert!(configured.is_absolute());
        let configured = fs::canonicalize(configured).unwrap();
        assert!(configured.starts_with(fs::canonicalize(repo.join(".git")).unwrap()));
        assert_eq!(fs::read(&configured).unwrap(), b"");
        assert!(paths
            .iter()
            .any(|path| fs::canonicalize(path).ok().as_ref() == Some(&configured)));
    }
}
