use crate::index_support::IndexOptions;
use ::cli_support::{cli_data_folder, write_building_answer, Glyphs};
use ::cli_support::ServeEnv;
use ::server_host::control::{request_project_uninit, WriteAnswer};
use ::store::location::{database_path_in, is_foreign_store_file, SQLITE_SIDE_SUFFIXES};
use ::index::remove_git_sync_hook_vcs;
use ::repo_state::GitVcs;
use ::index::DEFAULT_SYNC_HOOKS;
use std::io::{self, BufRead, Write};
use std::path::Path;

pub(crate) fn run_uninit(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let c = &g.colors;
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    if !goes_on_to_removal(root, folder.as_deref()) {
        writeln!(out, "{} Ting is not initialized in {}", c.paint(c.yellow, g.warn), root.display())?;
        return Ok(0);
    }
    if !options.force {
        write!(out, "{}", c.paint(c.yellow, &format!("{} This will permanently delete all Ting data. Continue? (y/N) ", g.warn)))?;
        out.flush()?;
        let mut answer = String::new(); input.read_line(&mut answer)?;
        if !answer.trim_end_matches(['\r', '\n']).eq_ignore_ascii_case("y") {
            writeln!(out, "{} Cancelled", c.paint(c.blue, g.info))?;
            return Ok(0);
        }
    }
    let state = env.state_dir_for_serve(err).map_err(io::Error::other)?;
    let faults = ::cli_support::process_fault_log(env.fault_log.as_deref(), &state);
    if let WriteAnswer::Building(place) =
        request_project_uninit(&state, faults.as_ref(), root, folder.as_deref(), true).map_err(io::Error::other)?
    {
        return write_building_answer(root, place, false, out);
    }
    let removed = remove_git_sync_hook_vcs(&GitVcs::default(), root, &DEFAULT_SYNC_HOOKS);
    if !removed.installed.is_empty() {
        let names = removed.installed.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ");
        let plural = if removed.installed.len() > 1 { "s" } else { "" };
        writeln!(out, "{} Removed git {names} sync hook{plural}", c.paint(c.blue, g.info))?;
    }
    writeln!(out, "{} Removed Ting from {}", c.paint(c.green, g.ok), root.display())?;
    Ok(0)
}

fn goes_on_to_removal(root: &Path, folder: Option<&str>) -> bool {
    let db = database_path_in(root, folder);
    if !std::fs::symlink_metadata(&db).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0) {
        return false;
    }
    let side_holds_rows = |suffix: &&str| {
        let mut side = db.clone().into_os_string();
        side.push(suffix);
        std::fs::symlink_metadata(side).is_ok_and(|metadata| !metadata.is_file() || metadata.len() > 0)
    };
    SQLITE_SIDE_SUFFIXES.iter().any(side_holds_rows) || !is_foreign_store_file(&db)
}
