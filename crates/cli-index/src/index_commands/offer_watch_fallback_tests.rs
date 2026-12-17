// codechi:test rit
use super::offer_watch_fallback;
use ::cli_support::ASCII_GLYPHS;
use ::shared::test_repo::TempDir;
use ::shared::test_repo::init_repo;
use ::shared::PROGRAM_NAME;
use ::shared::UNATTENDED_PROGRAM_NAME;
use ::watcher::WatchProbe;
use ::index::sync_hook_installed_in;
use ::index::DEFAULT_SYNC_HOOKS;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::VcsError;
use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Answers the working-copy question from the repository on disk, so these tests run no real git for it: a
/// folder holding `.git` is its own working-copy root, any other is not a working copy.
/// The real-git path is proved by crates/tessera/tests/sync/git_hooks_real.rs.
fn disk_vcs() -> FakeVcs {
    FakeVcs {
        working_copy_root: Box::new(|cwd| {
            if cwd.join(".git").is_dir() { Ok(cwd.to_path_buf()) } else { Err(VcsError::NotAWorkingCopy) }
        }),
        ..FakeVcs::default()
    }
}

/// The hooks folder from the repository on disk, so no real git is run for it: `.git/hooks` inside a
/// repository, none outside one.
fn disk_hooks_dir(root: &Path) -> Option<PathBuf> {
    root.join(".git").is_dir().then(|| root.join(".git").join("hooks"))
}

/// The disabled-watcher notice (ASCII glyphs) that opens every offer.
fn watch_notice() -> String {
    "|\n!  Live file watching is disabled here — CCTING_NO_WATCH=1 is set.\n\
     |\n•  Until you re-sync, the Ting index stays frozen — it will not pick up edits on its own.\n".to_string()
}

fn prompt() -> String {
    format!("How should Ting keep its index fresh?\n\
        1. Sync on git commit / pull / checkout (installs git hooks (recommended))\n\
        2. I'll run `{PROGRAM_NAME} sync` myself (fully manual)\n")
}

fn manual_guidance() -> String {
    format!("|\n•  Run `{PROGRAM_NAME} sync` after changing files to refresh the index.\n")
}

/// What the offer prints for `root` with `yes` and `answer` as the only input, with the watcher disabled.
fn offer_text(root: &Path, yes: bool, answer: &str) -> String {
    let mut out = Vec::new();
    offer_watch_fallback(root, yes, &disk_vcs(), &disk_hooks_dir, &probe(true), &mut Cursor::new(answer), &ASCII_GLYPHS, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

fn probe(disabled: bool) -> WatchProbe {
    let value = if disabled { "1" } else { "0" };
    let env = HashMap::from([("CCTING_NO_WATCH".into(), value.into())]);
    WatchProbe { env: Some(env), is_wsl: Some(false) }
}
#[test]
fn rit_disabled_watch_outside_a_working_copy_prints_framed_guidance() {
    let vcs = FakeVcs { working_copy_root: Box::new(|_| Err(VcsError::NotAWorkingCopy)), ..FakeVcs::default() };
    let mut out = Vec::new();
    offer_watch_fallback(Path::new("/project"), false, &vcs, &|_| None, &probe(true),
        &mut Cursor::new(""), &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), format!(concat!(
        "|\n!  Live file watching is disabled here — CCTING_NO_WATCH=1 is set.\n",
        "|\n•  Until you re-sync, the Ting index stays frozen — it will not pick up edits on its own.\n",
        "|\n•  Run `{} sync` after changing files to refresh the index.\n",
    ), PROGRAM_NAME));
}

mod integration {
    use super::*;

    #[test]
    fn rit_running_watcher_is_silent_and_a_plain_directory_gets_manual_guidance() {
        let tmp = TempDir::new("cli-watch-fallback");
        let mut out = Vec::new();
        offer_watch_fallback(&tmp.path, true, &disk_vcs(), &disk_hooks_dir, &probe(false), &mut Cursor::new(""), &ASCII_GLYPHS, &mut out).unwrap();
        assert!(out.is_empty());
        offer_watch_fallback(&tmp.path, true, &disk_vcs(), &disk_hooks_dir, &probe(true), &mut Cursor::new(""), &ASCII_GLYPHS, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("Live file watching is disabled here — CCTING_NO_WATCH=1 is set."));
        assert!(text.contains(&format!("Run `{PROGRAM_NAME} sync` after changing files")));
    }
    #[test]
    fn rit_yes_installs_owned_hooks_and_an_existing_install_is_not_offered_again() {
        let tmp = TempDir::new("cli-watch-hooks"); let root = init_repo(&tmp.join("repo"));
        let mut out = Vec::new();
        offer_watch_fallback(&root, true, &disk_vcs(), &disk_hooks_dir, &probe(true), &mut Cursor::new(""), &ASCII_GLYPHS, &mut out).unwrap();
        assert!(sync_hook_installed_in(&disk_vcs(), &root, disk_hooks_dir(&root), &DEFAULT_SYNC_HOOKS));
        assert!(String::from_utf8(out).unwrap().contains("Installed git post-commit, post-merge, post-checkout hooks"));
        let mut out = Vec::new();
        offer_watch_fallback(&root, false, &disk_vcs(), &disk_hooks_dir, &probe(true), &mut Cursor::new(""), &ASCII_GLYPHS, &mut out).unwrap();
        assert!(String::from_utf8(out).unwrap().contains("Git sync hooks are already installed"));
    }
    #[test]
    fn rit_cancelling_or_selecting_manual_never_installs_a_hook() {
        let tmp = TempDir::new("cli-watch-manual"); let root = init_repo(&tmp.join("repo"));
        for answer in ["", "2\n"] {
            let mut out = Vec::new();
            offer_watch_fallback(&root, false, &disk_vcs(), &disk_hooks_dir, &probe(true), &mut Cursor::new(answer), &ASCII_GLYPHS, &mut out).unwrap();
            assert!(String::from_utf8(out).unwrap().contains(&format!("`{PROGRAM_NAME} sync`")));
            assert!(!sync_hook_installed_in(&disk_vcs(), &root, disk_hooks_dir(&root), &DEFAULT_SYNC_HOOKS));
        }
    }
    #[test]
    fn rit_the_prompt_lists_both_choices_and_answer_two_gives_manual_guidance() {
        let tmp = TempDir::new("cli-watch-prompt"); let root = init_repo(&tmp.join("repo"));
        assert_eq!(offer_text(&root, false, "2\n"), format!("{}{}{}", watch_notice(), prompt(), manual_guidance()));
    }
    #[test]
    fn rit_end_of_input_an_interrupt_and_an_escape_each_skip_the_offer() {
        let tmp = TempDir::new("cli-watch-skip"); let root = init_repo(&tmp.join("repo"));
        let skipped = format!("|\n•  Skipped — run `{PROGRAM_NAME} sync` after changes to refresh the index.\n");
        for answer in ["", "\u{3}\n", "\u{1b}[A\n"] {
            assert_eq!(offer_text(&root, false, answer), format!("{}{}{}", watch_notice(), prompt(), skipped), "answer {answer:?}");
            assert!(!sync_hook_installed_in(&disk_vcs(), &root, disk_hooks_dir(&root), &DEFAULT_SYNC_HOOKS));
        }
    }
    #[test]
    fn rit_answer_one_installs_the_default_hooks_after_the_prompt() {
        let tmp = TempDir::new("cli-watch-answer-one"); let root = init_repo(&tmp.join("repo"));
        assert_eq!(offer_text(&root, false, "1\n"), format!("{}{}|\n*  Installed git post-commit, post-merge, post-checkout hooks — the index refreshes in the background after each.\n|\n•  Run `{PROGRAM_NAME} sync` anytime to refresh immediately.\n", watch_notice(), prompt()));
        assert!(sync_hook_installed_in(&disk_vcs(), &root, disk_hooks_dir(&root), &DEFAULT_SYNC_HOOKS));
    }
    #[test]
    fn rit_a_plain_directory_gets_manual_guidance_without_a_prompt() {
        let tmp = TempDir::new("cli-watch-plain-prompt");
        assert_eq!(offer_text(&tmp.path, false, "1\n"), format!("{}{}", watch_notice(), manual_guidance()));
    }
    #[test]
    fn rit_a_hooks_folder_that_cannot_be_created_is_a_warning_and_no_hook_is_written() {
        let tmp = TempDir::new("cli-watch-hooks-blocked"); let root = init_repo(&tmp.join("repo"));
        let hooks = root.join(".git").join("hooks");
        std::fs::remove_dir_all(&hooks).unwrap();
        std::fs::write(&hooks, "not a folder").unwrap();
        assert_eq!(offer_text(&root, true, ""), format!("{}|\n!  Could not install git hooks (could not access the git hooks directory). Run `{PROGRAM_NAME} sync` after changes instead.\n", watch_notice()));
        assert_eq!(std::fs::read_to_string(&hooks).unwrap(), "not a folder");
    }
    #[test]
    fn rit_a_non_shell_hook_is_left_unchanged_and_named_after_the_others_install() {
        let tmp = TempDir::new("cli-watch-non-shell"); let root = init_repo(&tmp.join("repo"));
        let hook = root.join(".git").join("hooks").join("post-commit");
        let user = "#!/usr/bin/env python3\nprint('user')\n";
        std::fs::write(&hook, user).unwrap();
        assert_eq!(offer_text(&root, true, ""), format!("{}|\n*  Installed git post-merge, post-checkout hooks — the index refreshes in the background after each.\n|\n•  Run `{PROGRAM_NAME} sync` anytime to refresh immediately.\n|\n!  Left your post-commit hook unchanged — it is not a shell script. Add `{UNATTENDED_PROGRAM_NAME} sync {}` to it to refresh the index there too.\n", watch_notice(), root.display()));
        assert_eq!(std::fs::read_to_string(&hook).unwrap(), user);
    }
}
