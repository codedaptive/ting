use super::{uninit_target_of, UninitTarget};
use crate::index_support::IndexOptions;
use ::builder::KeptIndexReason;
use ::cli_support::{cli_data_folder, write_building_answer, Glyphs};
use ::cli_support::ServeEnv;
use ::server_host::control::{request_project_uninit, WriteAnswer};
use ::store::location::{database_path_in, StoreFileVerdict};
use ::index::remove_git_sync_hook_vcs;
use ::repo_state::GitVcs;
use ::index::DEFAULT_SYNC_HOOKS;
use std::fmt::Display;
use std::io::{self, BufRead, Write};
use std::path::Path;

pub(crate) fn run_uninit(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let c = &g.colors;
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    let db = database_path_in(root, folder.as_deref());
    let doomed = match uninit_target_of(&db) {
        UninitTarget::NotInitialized => {
            write_not_initialized(root, g, out)?;
            return Ok(0);
        }
        UninitTarget::Kept(verdict) => {
            write_not_initialized(root, g, out)?;
            let reason = if verdict == StoreFileVerdict::Foreign { "foreign" } else { "unknown" };
            write_kept(db.display(), reason, g, out)?;
            return Ok(0);
        }
        UninitTarget::Remove => "all Ting data".to_string(),
        UninitTarget::RemoveUnjudged => format!("Ting's files in {}", root.display()),
    };
    if !options.force && !confirm_removal(&doomed, g, input, out)? {
        return Ok(0);
    }
    let state = env.state_dir_for_serve(err).map_err(io::Error::other)?;
    let faults = ::cli_support::process_fault_log(env.fault_log.as_deref(), &state);
    let removal = match request_project_uninit(&state, faults.as_ref(), root, folder.as_deref(), true)
        .map_err(io::Error::other)?
    {
        WriteAnswer::Building(place) => return write_building_answer(root, place, false, out),
        WriteAnswer::Guidance(guidance) => return writeln!(out, "{guidance}").map(|()| 1),
        WriteAnswer::Done(removal) => removal,
    };
    if removal.removed {
        remove_sync_hooks(root, g, out)?;
        writeln!(out, "{} Removed Ting from {}", c.paint(c.green, g.ok), root.display())?;
    } else {
        write_not_initialized(root, g, out)?;
    }
    for entry in &removal.kept {
        write_kept(&entry.path, wire_token(&entry.reason), g, out)?;
    }
    Ok(0)
}

fn confirm_removal(
    doomed: &str, g: &Glyphs, input: &mut dyn BufRead, out: &mut dyn Write,
) -> io::Result<bool> {
    let c = &g.colors;
    write!(out, "{}", c.paint(c.yellow, &format!("{} This will permanently delete {doomed}. Continue? (y/N) ", g.warn)))?;
    out.flush()?;
    let mut answer = String::new();
    input.read_line(&mut answer)?;
    let confirmed = answer.trim_end_matches(['\r', '\n']).eq_ignore_ascii_case("y");
    if !confirmed {
        writeln!(out, "{} Cancelled", c.paint(c.blue, g.info))?;
    }
    Ok(confirmed)
}

fn write_not_initialized(root: &Path, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    writeln!(out, "{} Ting is not initialized in {}", c.paint(c.yellow, g.warn), root.display())
}

fn write_kept(path: impl Display, reason: &str, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    writeln!(out, "{} Kept {path} ({reason})", c.paint(c.blue, g.info))
}

pub(super) fn wire_token(reason: &KeptIndexReason) -> &'static str {
    match reason {
        KeptIndexReason::Foreign => "foreign",
        KeptIndexReason::EditedGitignore => "editedGitignore",
        KeptIndexReason::Link => "link",
        KeptIndexReason::Lock => "lock",
        KeptIndexReason::KeyHeld => "keyHeld",
    }
}

fn remove_sync_hooks(root: &Path, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    let removed = remove_git_sync_hook_vcs(&GitVcs::default(), root, &DEFAULT_SYNC_HOOKS);
    if !removed.installed.is_empty() {
        let names = removed.installed.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ");
        let plural = if removed.installed.len() > 1 { "s" } else { "" };
        writeln!(out, "{} Removed git {names} sync hook{plural}", c.paint(c.blue, g.info))?;
    }
    Ok(())
}
