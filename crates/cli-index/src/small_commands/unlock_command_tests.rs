// codechi:test rit
mod integration {
    use super::super::unlock_command::unlock_command;
    use crate::initialized;
    use ::cli_support::ASCII_GLYPHS;
    use ::shared::test_support::TempDir;
    use ::store::location::DEFAULT_INDEX_DIR;
    use std::path::Path;

    fn run(cwd: &Path) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = unlock_command(&[cwd.to_string_lossy().into_owned()], cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn rit_stale_lock_is_removed() {
        let tmp = TempDir::new("unlock-index");
        initialized(&tmp);
        let lock = tmp.join(DEFAULT_INDEX_DIR).join("ccting.lock");
        std::fs::write(&lock, "stale\n").unwrap();
        let (status, out, err) = run(&tmp.path);
        assert_eq!((status, out.as_str(), err.as_str()), (0, "[OK] Removed stale lock artifacts. You can now run indexing again.\n", ""));
        assert!(!lock.exists());
    }

    #[test]
    fn rit_unrelated_server_writer_and_rebuild_files_are_untouched() {
        let tmp = TempDir::new("unlock-preserve");
        initialized(&tmp);
        std::fs::write(tmp.join(DEFAULT_INDEX_DIR).join("ccting.lock"), "stale\n").unwrap();
        for (name, bytes) in [("server.pid", "not-a-lock\n"), ("server.sock", "stale\n"), ("writer.pid", "writer\n"), ("rebuild.pid", "rebuild\n")] {
            std::fs::write(tmp.join(DEFAULT_INDEX_DIR).join(name), bytes).unwrap();
        }
        let (status, out, err) = run(&tmp.path);
        assert_eq!((status, out.as_str(), err.as_str()), (0, "[OK] Removed stale lock artifacts. You can now run indexing again.\n", ""));
        for (name, bytes) in [("server.pid", "not-a-lock\n"), ("server.sock", "stale\n"), ("writer.pid", "writer\n"), ("rebuild.pid", "rebuild\n")] {
            assert_eq!(std::fs::read_to_string(tmp.join(DEFAULT_INDEX_DIR).join(name)).unwrap(), bytes);
        }
    }

    #[test]
    fn rit_missing_lock_reports_nothing_to_do() {
        let tmp = TempDir::new("unlock-none");
        initialized(&tmp);
        assert_eq!(run(&tmp.path), (0, "[i] No stale lock files found - nothing to do\n".into(), String::new()));
    }
}
