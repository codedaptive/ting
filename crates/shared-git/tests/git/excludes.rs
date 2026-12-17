use std::path::{Path, PathBuf};
use shared::{test_repo::{git, init_repo}, test_support::TempDir};
use ccvcslib::{GitVcs, Vcs};

#[test]
fn ignore_rule_files_are_info_exclude_then_core_excludes_file_with_a_tilde_expanded() {
    let tmp = TempDir::new("vcs-rule-files");
    let repo = init_repo(&tmp.join("repo"));
    let exclude = repo.join(".git/info/exclude");
    git(&repo, &["config", "core.excludesFile", "~/tessera-it-ignore"]);
    let home = PathBuf::from(std::env::var("HOME").expect("HOME is set"));
    assert_eq!(GitVcs::default().ignore_rule_files(&repo), Ok(vec![exclude.clone(), home.join("tessera-it-ignore")]));
    let absolute = tmp.join("rules/ignore");
    git(&repo, &["config", "core.excludesFile", absolute.to_str().unwrap()]);
    assert_eq!(GitVcs::default().ignore_rule_files(&repo), Ok(vec![exclude, absolute]));
}

/// Set by `ignore_rule_files_with_core_excludes_file_unset` for the child it spawns: the temp folder holding `repo/`.
const CHILD_RULES_DIR: &str = "CCTING_VCS_RULE_FILES_CHILD_DIR";

#[test]
fn ignore_rule_files_with_core_excludes_file_unset() {
    // Re-enter this test in a process with isolated Git settings.
    if let Ok(dir) = std::env::var(CHILD_RULES_DIR) {
        let plain = Path::new(&dir);
        let repo = plain.join("repo");
        assert_eq!(GitVcs::default().ignore_rule_files(plain), Ok(vec![]));
        assert_eq!(GitVcs::default().ignore_rule_files(&repo), Ok(vec![repo.join(".git/info/exclude")]));
        return;
    }
    let tmp = TempDir::new("vcs-rule-files-unset");
    let repo = init_repo(&tmp.join("repo"));
    // Not `git()`, which asserts success: git exits 5 when the key is already absent, and either way it is unset.
    // The same variables `git()` removes are removed here, so an inherited GIT_DIR cannot point it at another repo.
    let _ = std::process::Command::new("git")
        .args(["config", "--unset", "core.excludesFile"])
        .current_dir(&repo)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .status();
    let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args(["--exact", "excludes::ignore_rule_files_with_core_excludes_file_unset", "--test-threads=1"])
        .env(CHILD_RULES_DIR, &tmp.path)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}
