//! The fork's default-indexing init flow: the machine server's builder makes the data folder and builds the index;
//! the CLI asks and prints (server spec rule 40).

use ::cli_support_server::effective_home;
use cli_index_notices::{foreign_db_remedy, init_data_dir_notice};
use super::offer_index_ignored_repos::offer_index_ignored_repos;
use cli_index_offers::offer_watch_fallback;
use super::request_index_build::request_index_build;
use cli_index_progress::{phase_line, print_index_result, verbose_progress};
use cli_index_progress::{IndexOptions, LogStyle};
use ::builder_protocol::InitAnswer;
use index_data::IndexResult;
use index_data::{IndexPhase, IndexProgress};
use cli_support_requests::cli_data_folder;
use cli_support_terminal::{clack_intro, clack_log, clack_outro, ClackLevel, Glyphs};
use ::cli_support_server::ServeEnv;
use ::server_host_control::control::request_project_init;
use ::shared_paths::sensitive_path::unsafe_index_root_reason;
use vcs_worktree::canonical_with_missing_tail;
use ::shared::PROGRAM_NAME;
use ::store_location::index_dir_name;
use ::store_location::database_path;
use ::store_location::has_foreign_db_file;
use ::store_location::has_key_refused_db_file;
use ::store_location::DATABASE_FILENAME;
use ccvcslib::GitVcs;
use ::watcher_policy::WatchProbe;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::Instant;

/// Refuses an unsafe root (unless `--force`) and a data folder holding a file that is not a SQLite database, then
/// asks the machine server's builder to initialize `root` (`request_project_init`), which indexes this exact
/// project regardless of `--index`. An already initialized project gets the "Already initialized" warning and the
/// index/sync hint, then the hook offer. Prints in clack's frame as the fork does: the intro first, each message a
/// clack log line, and an outro: "Done" after a build, empty after each early return. A new build's header
/// ("Initialized in" and the data-folder notice) prints at its first progress report, followed by a dim rail line and
/// the fork's line for each new phase, or under `--verbose` by timestamped lines; with no report it prints after the
/// answer. The builder's warnings go to `err`. Refusals, a failed request (the dispatcher prints it) and a failed
/// progress write (nothing more prints after it) fail the command; hook-offer errors are ignored. An unsuccessful
/// build is printed without changing the command's exit code. A new build that created no nodes gets the
/// gitignored-repositories offer before the hook offer (fork `codegraph.ts:824`), interactive when `terminal` and
/// not `--yes`; its re-index prints as the build did, without the header, and leaves the exit code as it is.
pub fn run_init(
    root: &Path, options: &IndexOptions, terminal: bool, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    clack_intro("Initializing Ting", g, out)?;
    if let Some(reason) = unsafe_index_root_reason(root, effective_home(env).as_deref()).filter(|_| !options.force) {
        clack_log(ClackLevel::Error, &format!("Refusing to initialize in {} — it looks like {reason}.", root.display()), g, out)?;
        clack_log(ClackLevel::Info, "Run this inside a specific project directory, or pass --force if you really mean to index everything under it.", g, out)?;
        clack_outro("", g, out)?;
        return Ok(1);
    }
    // The foreign-db and schemaless messages name the physical target, where the file is; the data-folder notice
    // names the selected folder, so a symlink target's name never reads as a WSL directory choice.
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
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    let start = Instant::now();
    let mut progress = InitProgress { verbose: options.verbose, header: false, last_phase: None, verbose_state: (None, -1), error: None };
    let answer = request_project_init(&state, root, folder.as_deref(), true, &mut |report| {
        if progress.error.is_none() {
            let elapsed = start.elapsed().as_secs_f64();
            progress.error = print_report(&mut progress, &report, elapsed, root, &selected_dir, g, out).err();
        }
    }).map_err(io::Error::other)?;
    if let Some(error) = progress.error {
        return Err(error);
    }
    let (build, schemaless_rebuilt) = match answer {
        InitAnswer::Built { build, schemaless_rebuilt } => (build, schemaless_rebuilt),
        InitAnswer::AlreadyInitialized { .. } => {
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
        // The re-index prints as the build did, without the header: a dim rail line unless verbose, then each
        // report's timestamped line under verbose, else a line for each new phase.
        let mut reindex = |out: &mut dyn Write| {
            if !options.verbose {
                writeln!(out, "{}", g.colors.paint(g.colors.dim, g.rail))?;
            }
            let (mut last_phase, mut verbose_state) = (None, (None, -1));
            let mut print = |report: &IndexProgress, elapsed: f64, out: &mut dyn Write| match options.verbose {
                true => verbose_progress(&mut verbose_state, elapsed, report, g, out),
                false => phase_line(&mut last_phase, report, out),
            };
            request_index_build(&state, root, folder.as_deref(), false, &mut print, g, out, err)
        };
        offer_index_ignored_repos(root, terminal && !options.yes, LogStyle::Clack, &mut reindex, input, g, out)?;
    }
    offer_hooks(root, options, input, g, out);
    clack_outro("Done", g, out)?;
    Ok(0)
}

/// What the progress callback keeps between reports: whether `--verbose` was given, whether the build's header is
/// out, the phase-line and verbose-line states, and the first write error, after which nothing more prints.
struct InitProgress {
    verbose: bool,
    header: bool,
    last_phase: Option<IndexPhase>,
    verbose_state: (Option<IndexPhase>, i64),
    error: Option<io::Error>,
}

mod report;
use report::{print_report, report_build};

/// The git sync-hook offer; its failures are ignored, as the fork ignores them.
fn offer_hooks(root: &Path, options: &IndexOptions, input: &mut dyn BufRead, g: &Glyphs, out: &mut dyn Write) {
    let git = GitVcs::default();
    let _ = offer_watch_fallback(root, options.yes, &git, &|r: &Path| git.hooks_dir(r).ok(), &WatchProbe::default(), input, g, out);
}
