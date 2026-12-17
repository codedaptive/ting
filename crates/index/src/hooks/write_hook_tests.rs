// codechi:test rit
use super::write_hook::write_hook;
use ::repo_state::git::temp_dir;

#[test]
fn write_hook_writes_the_content_or_errs() {
    let dir = temp_dir("write-hook");
    // (relative path, content, written)
    let rows: &[(&str, &str, bool)] = &[
        ("post-commit", "#!/bin/sh\n", true),
        ("post-merge", "", true),
        ("missing/post-commit", "x", false),
    ];
    for &(rel, content, written) in rows {
        let file = dir.join(rel);
        let result = write_hook(&file, content);
        assert_eq!(result.is_ok(), written, "row {rel}: {result:?}");
        if !written {
            continue;
        }
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            content,
            "row {rel}"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o755, "row {rel}");
        }
    }
}
