use host_lock_index::writer_pid_path;
use shared::test_support::TempDir;
use std::path::Path;
use std::process::Command;
use store::location::DEFAULT_INDEX_DIR;

#[test]
fn rit_recovery_writer_pid_path_follows_the_owner_selected_data_directory() {
    // Keep the owner's environment local to a child running this same test.
    if let Some(root) = std::env::var_os("CCTING_WRITER_SPELLING") {
        let expected = std::env::var_os("CCTING_WRITER_EXPECTED").unwrap();
        assert_eq!(
            writer_pid_path(Path::new(&root), "writer.pid"),
            Path::new(&expected)
        );
        return;
    }

    let tmp = TempDir::new("writer-owner-dir");
    let real = std::fs::canonicalize(&tmp.path).unwrap();
    for configured in [None, Some(".custom")] {
        let expected = real
            .join(configured.unwrap_or(DEFAULT_INDEX_DIR))
            .join("writer.pid");
        let mut child = Command::new(std::env::current_exe().unwrap());
        child
            .args([
                "--exact",
                "rit_recovery_writer_pid_path_follows_the_owner_selected_data_directory",
            ])
            .env("CCTING_WRITER_SPELLING", &tmp.path)
            .env("CCTING_WRITER_EXPECTED", expected)
            .env_remove("CCTING_DIR");
        if let Some(value) = configured {
            child.env("CCTING_DIR", value);
        }
        let output = child.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed;"),
            "{output:?}"
        );
    }
}
