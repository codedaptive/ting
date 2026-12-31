// codechi:test rit
use super::test_project::project;
use ::store::location::DEFAULT_INDEX_DIR;
use super::writer_pid_path;
use ::store::location::WRITER_LOCK_FILE;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const CHILD: &str = "writer::writer_pid_path_tests::writer_path_environment_child";

#[cfg(unix)]
#[test]
fn rit_is_in_the_projects_index_folder_by_its_real_path() {
    let (tmp, root) = project("writer-path", "p");
    let link = tmp.join("link");
    std::os::unix::fs::symlink(&root, &link).unwrap();
    let real = std::fs::canonicalize(&root).unwrap();
    assert_eq!(
        writer_pid_path(&link, WRITER_LOCK_FILE),
        real.join(DEFAULT_INDEX_DIR).join("writer.pid")
    );
    // A root that does not exist stays as written.
    let missing = tmp.join("missing");
    assert_eq!(
        writer_pid_path(&missing, "rebuild.pid"),
        missing.join(DEFAULT_INDEX_DIR).join("rebuild.pid")
    );
}

/// Runs the child with `CCTING_DIR` as given (unset for None); the child checks `spelling` names `expected`.
/// A child process keeps the environment change away from the parallel tests of this one.
fn environment_case(configured: Option<&str>, spelling: &Path, expected: &Path) -> Output {
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    command
        .args(["--exact", CHILD, "--nocapture", "--test-threads=1"])
        .env("CCTING_WRITER_SPELLING", spelling)
        .env("CCTING_WRITER_EXPECTED", expected)
        .env_remove("CCTING_DIR");
    if let Some(value) = configured {
        command.env("CCTING_DIR", value);
    }
    let output = command.output().expect("run and reap writer path child");
    assert!(
        output.status.success(),
        "child failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed;"),
        "the exact child test did not run: {output:?}"
    );
    output
}

#[test]
fn writer_path_environment_child() {
    let (Some(spelling), Some(expected)) = (
        std::env::var_os("CCTING_WRITER_SPELLING"),
        std::env::var_os("CCTING_WRITER_EXPECTED"),
    ) else {
        return;
    };
    assert_eq!(
        writer_pid_path(Path::new(&spelling), WRITER_LOCK_FILE),
        PathBuf::from(expected)
    );
}

#[test]
fn rit_recovery_writer_pid_path_follows_the_owner_selected_data_directory() {
    let (_tmp, root) = project("writer-owner-dir", "p");
    let real = std::fs::canonicalize(&root).unwrap();
    environment_case(None, &root, &real.join(DEFAULT_INDEX_DIR).join(WRITER_LOCK_FILE));
    environment_case(Some(".custom"), &root, &real.join(".custom").join(WRITER_LOCK_FILE));
}

#[cfg(unix)]
#[test]
fn rit_recovery_writer_pid_path_resolves_symlink_spellings_into_the_owner_directory() {
    let (tmp, root) = project("writer-owner-link", "p");
    let link = tmp.join("link");
    std::os::unix::fs::symlink(&root, &link).unwrap();
    let expected = std::fs::canonicalize(&root)
        .unwrap()
        .join(".custom")
        .join(WRITER_LOCK_FILE);
    environment_case(Some(".custom"), &link, &expected);
    environment_case(Some(".custom"), &root, &expected);
}

#[test]
fn rit_recovery_writer_pid_path_keeps_a_missing_root_as_written_under_the_owner_directory() {
    let (tmp, _root) = project("writer-owner-missing", "p");
    let missing = tmp.join("missing");
    environment_case(
        Some(".custom"),
        &missing,
        &missing.join(".custom").join(WRITER_LOCK_FILE),
    );
}
