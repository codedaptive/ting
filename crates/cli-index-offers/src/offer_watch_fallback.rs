//! The init offer for projects whose live watcher_policy is disabled.

use ::cli_support_terminal::{clack_log, ClackLevel, Glyphs};
use ::shared::PROGRAM_NAME;
use ::shared::UNATTENDED_PROGRAM_NAME;
use ::index_hooks::install_sync_hook_in;
use ::index_hooks::is_git_repo_vcs;
use ::index_hooks::sync_hook_installed_in;
use ::watcher_policy::watch_disabled_reason;
use ccvcslib::Vcs;
use ::index_hooks::GitHookName;
use ::index_hooks::GitHookResult;
use ::watcher_policy::WatchProbe;
use ::index_hooks::DEFAULT_SYNC_HOOKS;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

/// Explains the disabled watcher_policy and offers the owner's git hooks, including default hook install under
/// `--yes`. Each notice is a clack log line at the fork's level; the hook-choice prompt is plain lines.
/// EOF/cancellation skips the offer; hook installation is never reimplemented by the CLI.
/// `vcs` answers whether `root` is in a working copy; `hooks_dir` names the hooks folder for `root` (`None`: none),
/// and is asked only once the watcher_policy is known to be disabled, so a live watcher_policy costs no version-control call.
pub fn offer_watch_fallback(
    root: &Path, yes: bool, vcs: &dyn Vcs, hooks_dir: &dyn Fn(&Path) -> Option<PathBuf>, probe: &WatchProbe,
    input: &mut dyn BufRead, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let Some(reason) = watch_disabled_reason(root, probe) else { return Ok(()); };
    clack_log(ClackLevel::Warn, &format!("Live file watching is disabled here — {reason}."), g, out)?;
    clack_log(ClackLevel::Info, "Until you re-sync, the Ting index stays frozen — it will not pick up edits on its own.", g, out)?;
    let manual = |out: &mut dyn Write| clack_log(ClackLevel::Info,
        &format!("Run `{PROGRAM_NAME} sync` after changing files to refresh the index."), g, out);
    if !is_git_repo_vcs(vcs, root) { return manual(out); }
    let hooks_dir = hooks_dir(root);
    if sync_hook_installed_in(vcs, root, hooks_dir.clone(), &DEFAULT_SYNC_HOOKS) {
        return clack_log(ClackLevel::Info,
            "Git sync hooks are already installed — the index refreshes after commit / pull / checkout.", g, out);
    }
    if !yes {
        match read_hook_choice(input, out)? {
            HookChoice::Install => {},
            HookChoice::Manual => return manual(out),
            HookChoice::Skipped => return clack_log(ClackLevel::Info,
                &format!("Skipped — run `{PROGRAM_NAME} sync` after changes to refresh the index."), g, out),
        }
    }
    report_hook_installation(root, install_sync_hook_in(vcs, root, hooks_dir, &DEFAULT_SYNC_HOOKS), g, out)
}

enum HookChoice { Install, Manual, Skipped }

fn read_hook_choice(input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<HookChoice> {
    writeln!(out, "How should Ting keep its index fresh?")?;
    writeln!(out, "1. Sync on git commit / pull / checkout (installs git hooks (recommended))")?;
    writeln!(out, "2. I'll run `{PROGRAM_NAME} sync` myself (fully manual)")?;
    out.flush()?;
    let mut answer = String::new();
    if input.read_line(&mut answer)? == 0 || answer.contains(['\u{3}', '\u{1b}']) {
        return Ok(HookChoice::Skipped);
    }
    if matches!(answer.trim().to_lowercase().as_str(), "2" | "manual" | "n" | "no") {
        return Ok(HookChoice::Manual);
    }
    Ok(HookChoice::Install)
}

fn report_hook_installation(root: &Path, result: GitHookResult, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let names = |hooks: &[GitHookName]| hooks.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ");
    if !result.installed.is_empty() {
        let plural = if result.installed.len() > 1 { "s" } else { "" };
        clack_log(ClackLevel::Success, &format!("Installed git {} hook{plural} — the index refreshes in the background after each.",
            names(&result.installed)), g, out)?;
        clack_log(ClackLevel::Info, &format!("Run `{PROGRAM_NAME} sync` anytime to refresh immediately."), g, out)?;
    } else {
        let reason = result.skipped.map(|s| format!(" ({s})")).unwrap_or_default();
        clack_log(ClackLevel::Warn, &format!("Could not install git hooks{reason}. Run `{PROGRAM_NAME} sync` after changes instead."), g, out)?;
    }
    if !result.unsupported.is_empty() {
        let (plural, subject, target) = if result.unsupported.len() > 1 { ("s", "they are", "them") } else { ("", "it is", "it") };
        clack_log(ClackLevel::Warn, &format!("Left your {} hook{plural} unchanged — {subject} not a shell script. Add `{UNATTENDED_PROGRAM_NAME} sync {}` to {target} to refresh the index there too.",
            names(&result.unsupported), root.display()), g, out)?;
    }
    Ok(())
}
