use super::*;

pub(super) fn error_log_cases(cases: &mut crate::Cases) {
    for (name, init, error) in [
        ("zit_init_writes_errors_log", true, true),
        ("zit_index_writes_errors_log", false, true),
        ("zit_init_removes_clean_errors_log", true, false),
        ("zit_index_removes_clean_errors_log", false, false),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            if !init {
                assert!(build(client, root, true, false).success);
            }
            let folder = repo.join("cg-alt");
            std::fs::create_dir_all(&folder).unwrap();
            let log = folder.join("errors.log");
            std::fs::write(&log, b"old log\n").unwrap();
            if error {
                std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o000)).unwrap();
            }
            let answer = build(client, root, init, false);
            std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o644)).unwrap();
            if error {
                assert_eq!(answer.files_errored, 1);
                let text = std::fs::read_to_string(&log).unwrap();
                let (header, body) = text.split_once('\n').unwrap();
                let stamp = header.strip_prefix("Ting Error Log - ").unwrap();
                assert_eq!(stamp.len(), 24);
                for (i, byte) in stamp.bytes().enumerate() {
                    match i {
                        4 | 7 => assert_eq!(byte, b'-'),
                        10 => assert_eq!(byte, b'T'),
                        13 | 16 => assert_eq!(byte, b':'),
                        19 => assert_eq!(byte, b'.'),
                        23 => assert_eq!(byte, b'Z'),
                        _ => assert!(byte.is_ascii_digit()),
                    }
                }
                assert_eq!(
                    body,
                    "1 files with errors\n\nsrc/a.rs: Failed to read file: Permission denied (os error 13)\n"
                );
            } else {
                assert_eq!(answer.files_errored, 0);
                assert!(!log.exists());
            }
        });
    }
}

pub(super) fn quiet_cases(cases: &mut crate::Cases) {
    for (name, error) in [
        ("zit_quiet_clean_index_preserves_errors_log", false),
        ("zit_quiet_errored_index_preserves_errors_log", true),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"));
            let client = guard.client.as_ref().unwrap();
            assert!(build(client, root, true, false).success);
            let log = repo.join("cg-alt/errors.log");
            std::fs::write(&log, b"planted log\n").unwrap();
            if error {
                std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o000)).unwrap();
            }
            let answer = build(client, root, false, true);
            std::fs::set_permissions(repo.join("src/a.rs"), std::fs::Permissions::from_mode(0o644)).unwrap();
            assert_eq!(answer.files_errored, usize::from(error));
            assert_eq!(std::fs::read(&log).unwrap(), b"planted log\n");
        });
    }
}
