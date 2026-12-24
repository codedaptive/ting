use ::cli_support::effective_home;
use super::{foreign_db_remedy, init_data_dir_notice, offer_index_ignored_repos, offer_watch_fallback, reindex_build};
use crate::index_support::{index_result_from_build_answer, phase_line, print_index_result, verbose_progress};
use crate::index_support::{IndexOptions, LogStyle};
use ::builder::{BuildAnswer, InitAnswer};
use ::index::{IndexPhase, IndexProgress};
use ::cli_support::{cli_data_folder, clack_intro, clack_log, clack_outro, ClackLevel, Glyphs};
use ::cli_support::ServeEnv;
use ::server_core::protocol::building_answer::building_answer;
use ::server_host::control::{request_project_init, WriteAnswer};
use ::shared::unsafe_index_root_reason;
use ::shared::git::canonical_with_missing_tail;
use ::shared::PROGRAM_NAME;
use ::store::location::index_dir_name;
use ::store::location::database_path;
use ::store::location::has_foreign_db_file;
use ::store::location::has_key_refused_db_file;
use ::store::location::DATABASE_FILENAME;
use ::repo_state::GitVcs;
use ::watcher::WatchProbe;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::Instant;

pub(crate) fn run_init(
    root: &Path, options: &IndexOptions, terminal: bool, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    if let Some(guidance) = ::server_core::protocol::lineage_guidance_over(root) {
        return ::cli_support::write_lineage_guidance(&guidance, false, out);
    }
    clack_intro("Initializing Ting", g, out)?;
    if let Some(reason) = unsafe_index_root_reason(root, effective_home(env).as_deref()).filter(|_| !options.force) {
        clack_log(ClackLevel::Error, &format!("Refusing to initialize in {} — it looks like {reason}.", root.display()), g, out)?;
        clack_log(ClackLevel::Info, "Run this inside a specific project directory, or pass --force if you really mean to index everything under it.", g, out)?;
        clack_outro("", g, out)?;
        return Ok(1);
    }
    let selected_db_path = database_path(root);
    let db_path = canonical_with_missing_tail(&selected_db_path);
    let mut selected_dir = selected_db_path;
    selected_dir.pop();
    let mut data_dir = db_path.clone();
    data_dir.pop();
    if has_foreign_db_file(root) {
        clack_log(ClackLevel::Error, &format!("{} is not a SQLite database, so it cannot be rebuilt in place.", db_path.display()), g, out)?;
        clack_log(ClackLevel::Info, &foreign_db_remedy(&data_dir, has_key_refused_db_file(root)), g, out)?;
        clack_outro("", g, out)?;
        return Ok(1);
    }
    let state = env.state_dir_for_serve(err).map_err(io::Error::other)?;
    let faults = ::cli_support::process_fault_log(env.fault_log.as_deref(), &state);
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    let start = Instant::now();
    let mut progress = InitProgress { verbose: options.verbose, header: false, last_phase: None, verbose_state: (None, -1), error: None };
    let answer = request_project_init(&state, faults.as_ref(), root, folder.as_deref(), true, &mut |report| {
        if progress.error.is_none() {
            let elapsed = start.elapsed().as_secs_f64();
            let report = IndexProgress::from(report);
            progress.error = print_report(&mut progress, &report, elapsed, root, &selected_dir, g, out).err();
        }
    }).map_err(io::Error::other)?;
    if let Some(error) = progress.error {
        return Err(error);
    }
    let (build, schemaless_rebuilt) = match answer {
        WriteAnswer::Guidance(guidance) => return writeln!(out, "{guidance}").map(|()| 1),
        WriteAnswer::Building(place) => {
            let (note, code) = building_answer(root, place, false);
            clack_log(ClackLevel::Info, &note, g, out)?;
            clack_outro("", g, out)?;
            return Ok(code);
        }
        WriteAnswer::Done(InitAnswer::Built { build, schemaless_rebuilt }) => (build, schemaless_rebuilt),
        WriteAnswer::Done(InitAnswer::AlreadyInitialized { .. }) => {
            clack_log(ClackLevel::Warn, &format!("Already initialized in {}", root.display()), g, out)?;
            clack_log(ClackLevel::Info, &format!("Use \"{PROGRAM_NAME} index\" to re-index or \"{PROGRAM_NAME} sync\" to update"), g, out)?;
            offer_hooks(root, options, input, g, out);
            clack_outro("", g, out)?;
            return Ok(0);
        }
    };
    if schemaless_rebuilt {
        clack_log(ClackLevel::Warn, &format!("Found a {DATABASE_FILENAME} without the Ting schema in {} (left by an interrupted init?) — rebuilding it.", data_dir.display()), g, out)?;
    }
    report_build(root, &selected_dir, &build, progress.header, g, out, err)?;
    if build.nodes_created == 0 {
        let mut reindex = |out: &mut dyn Write| {
            if !options.verbose {
                writeln!(out, "{}", g.colors.paint(g.colors.dim, g.rail))?;
            }
            let (mut last_phase, mut verbose_state) = (None, (None, -1));
            let mut print = |report: &IndexProgress, elapsed: f64, out: &mut dyn Write| match options.verbose {
                true => verbose_progress(&mut verbose_state, elapsed, report, g, out),
                false => phase_line(&mut last_phase, report, out),
            };
            reindex_build(&state, faults.as_ref(), root, folder.as_deref(), &mut print, g, out, err)
        };
        if let Some(Err(guidance)) = offer_index_ignored_repos(
            root, terminal && !options.yes, LogStyle::Clack, &mut reindex, input, g, out,
        )? {
            return ::cli_support::write_lineage_guidance(&guidance, false, out);
        }
    }
    offer_hooks(root, options, input, g, out);
    clack_outro("Done", g, out)?;
    Ok(0)
}

struct InitProgress {
    verbose: bool,
    header: bool,
    last_phase: Option<IndexPhase>,
    verbose_state: (Option<IndexPhase>, i64),
    error: Option<io::Error>,
}

fn print_report(
    progress: &mut InitProgress, report: &IndexProgress, elapsed: f64, root: &Path, selected_dir: &Path, g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    if !progress.header {
        progress.header = true;
        print_header(root, selected_dir, g, out)?;
        if !progress.verbose {
            writeln!(out, "{}", g.colors.paint(g.colors.dim, g.rail))?;
        }
    }
    if progress.verbose {
        return verbose_progress(&mut progress.verbose_state, elapsed, report, g, out);
    }
    phase_line(&mut progress.last_phase, report, out)
}

fn print_header(root: &Path, selected_dir: &Path, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    clack_log(ClackLevel::Success, &format!("Initialized in {}", root.display()), g, out)?;
    if let Some(notice) = init_data_dir_notice(selected_dir, &index_dir_name()) {
        clack_log(ClackLevel::Info, &notice, g, out)?;
    }
    Ok(())
}

fn report_build(
    root: &Path, selected_dir: &Path, build: &BuildAnswer, header_printed: bool, g: &Glyphs, out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    if !header_printed {
        print_header(root, selected_dir, g, out)?;
    }
    for warning in &build.warnings {
        writeln!(err, "{} {warning}", g.warn)?;
    }
    print_index_result(&index_result_from_build_answer(build), true, LogStyle::Clack, g, out)
}

fn offer_hooks(root: &Path, options: &IndexOptions, input: &mut dyn BufRead, g: &Glyphs, out: &mut dyn Write) {
    let git = GitVcs::default();
    let _ = offer_watch_fallback(root, options.yes, &git, &|r: &Path| git.hooks_dir(r).ok(), &WatchProbe::default(), input, g, out);
}
