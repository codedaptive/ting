// codechi:test rit
use super::{index_maintenance_command, run_uninit};
use crate::index_support::IndexOptions;
use crate::initialized;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;
use ::store::location::DEFAULT_INDEX_DIR;
use std::io::Cursor;

#[test]
fn zut_wire_token_names_each_kept_reason_as_the_builder_sends_it() {
    use ::builder::KeptIndexReason;
    for (reason, token) in [
        (KeptIndexReason::Foreign, "foreign"),
        (KeptIndexReason::EditedGitignore, "editedGitignore"),
        (KeptIndexReason::Link, "link"),
        (KeptIndexReason::Lock, "lock"),
        (KeptIndexReason::KeyHeld, "keyHeld"),
    ] {
        assert_eq!(super::run_uninit::wire_token(&reason), token, "{reason:?}");
    }
}

#[test]
fn rit_ansi_uninitialized_warning_colors_only_the_glyph() {
    let tmp = TempDir::new("cli-uninit-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    assert_eq!(run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Cursor::new(""), &mut out, &mut Vec::new()).unwrap(), 0);
    assert_eq!(String::from_utf8(out).unwrap(), format!("\x1b[33m⚠\x1b[0m Ting is not initialized in {}\n", tmp.path.display()));
}

#[test]
fn rit_ansi_confirmation_colors_the_entire_prompt() {
    let tmp = TempDir::new("cli-uninit-prompt-ansi");
    initialized(&tmp);
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Cursor::new("n\n"), &mut out, &mut Vec::new()).unwrap();
    assert!(String::from_utf8(out).unwrap().starts_with("\x1b[33m⚠ This will permanently delete all Ting data. Continue? (y/N) \x1b[0m"));
}

#[test]
fn rit_ansi_cancelled_colors_info_glyph() {
    let tmp = TempDir::new("cli-uninit-cancel-ansi");
    initialized(&tmp);
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Cursor::new("n\n"), &mut out, &mut Vec::new()).unwrap();
    assert!(String::from_utf8(out).unwrap().ends_with("\x1b[34mℹ\x1b[0m Cancelled\n"));
}

#[test]
fn rit_uninitialized_uninit_is_a_successful_no_op_without_reading_confirmation() {
    let tmp = TempDir::new("cli-uninit-missing"); let mut out = Vec::new();
    assert_eq!(run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &ASCII_GLYPHS,
        &mut Cursor::new("y\n"), &mut out, &mut Vec::new()).unwrap(), 0);
    assert!(String::from_utf8(out).unwrap().contains("Ting is not initialized in"));
    assert!(!tmp.join(DEFAULT_INDEX_DIR).exists());
}

mod integration {
    use super::*;

    #[test]
    fn zit_uninit_classifies_the_own_database_before_requesting_the_server() {
        let rows = [
            ("foreign", Some("foreign")),
            ("pending wal", None),
            #[cfg(unix)]
            ("unreadable", Some("unknown")),
        ];
        for (case, kept) in rows {
            let tmp = TempDir::new("cli-uninit-target");
            let db = tmp.join(DEFAULT_INDEX_DIR).join("ccting.db");
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            std::fs::write(&db, [b'x'; 512]).unwrap();
            if case == "pending wal" {
                std::fs::write(db.with_file_name("ccting.db-wal"), [1]).unwrap();
            }
            #[cfg(unix)]
            let original = if case == "unreadable" {
                use std::os::unix::fs::PermissionsExt;
                let permissions = std::fs::metadata(&db).unwrap().permissions();
                std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o000)).unwrap();
                if std::fs::File::open(&db).is_ok() {
                    std::fs::set_permissions(&db, permissions).unwrap();
                    panic!("{case}: the file stays readable at mode 000, so the row cannot prove Unknown");
                }
                Some(permissions)
            } else {
                None
            };
            let env = ServeEnv { state_dir: Some("relative".into()), ..ServeEnv::default() };
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let status = index_maintenance_command("uninit", &["--force".into()], &tmp.path, &env, &ASCII_GLYPHS, false,
                &mut Cursor::new(""), &mut out, &mut err);
            #[cfg(unix)]
            if let Some(permissions) = original {
                std::fs::set_permissions(&db, permissions).unwrap();
            }
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            if let Some(reason) = kept {
                assert_eq!(status, 0, "{case}: {err}");
                assert_eq!(out, format!("[!] Ting is not initialized in {}\n[i] Kept {} ({reason})\n", tmp.path.display(), db.display()), "{case}");
                assert!(err.is_empty(), "{case}: {err}");
            } else {
                assert_eq!(status, 1, "{case}: {err}");
                assert!(!out.contains("Ting is not initialized"), "{case}: {out}");
                assert!(err.contains("Failed to uninitialize: CCTING_STATE_DIR must be an absolute path"), "{case}: {err}");
            }
            assert_eq!(std::fs::read(db).unwrap(), [b'x'; 512], "{case}");
        }
    }
}
