//! Full rebuild of exactly the selected project, never an explicit path's ancestor: the machine server's builder
//! discards and rebuilds the index; the CLI asks and prints (server spec rule 40).

use ::cli_support::effective_home;
use ::cli_support::index_commands::resolve_project_path;
use cli_index_progress::{index_result_from_build_answer, print_index_result, verbose_progress};
use cli_index_progress::{IndexOptions, LogStyle};
use ::cli_support::{cli_data_folder, Glyphs};
use ::cli_support::ServeEnv;
use super::offer_index_ignored_repos::offer_index_ignored_repos;
use super::request_index_build::request_index_build;
use ::shared::unsafe_index_root_reason;
use ::shared_paths::resolve_path;
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
use ::index::IndexProgress;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

/// Applies the explicit-path refusal and the not-initialized check, then asks the machine server's builder to
/// rebuild the root (`request_project_index`); the builder holds the writer, discards, rebuilds and, unless quiet,
/// writes `errors.log`. Under `--verbose` (and not quiet) only phase changes, five-point percentage steps, final items
/// and bounded scan counts print, timestamped in seconds from "Indexing project". A failed progress write stops those
/// lines and fails the command once the build returns. The builder's warnings go to `err`. Quiet prints nothing to `out` after admission and exits 1 for an
/// unsuccessful build (the warnings still go to `err`), but never hides admission diagnostics; a failed request is
/// the returned failure, which the dispatcher prints. The state dir's `CCTING_NO_DAEMON` notice goes to `err`, quiet or not (spec rule 42).
/// Admission lines colour their glyph as the fork's `error`/`info` helpers do (codegraph.ts:1008-1018).
/// A build that created no nodes gets the gitignored-repositories offer (fork `codegraph.ts:972`), interactive
/// when `terminal` and answered from `input`; an accepted offer's re-index, run as this build was, is the build
/// whose success decides the exit code.
pub fn run_index(
    cwd: &Path, options: &IndexOptions, terminal: bool, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let c = &g.colors;
    let root: PathBuf = match options.path.as_deref().filter(|p| !p.is_empty()) {
        Some(path) => resolve_path(cwd, Path::new(path)),
        None => resolve_project_path(None, cwd),
    };
    if let Some(reason) = unsafe_index_root_reason(&root, effective_home(env).as_deref()).filter(|_| !options.force) {
        writeln!(err, "{} Refusing to index {} — it looks like {reason}. Pass --force to override.", c.paint(c.red, g.err), root.display())?;
        return Ok(1);
    }
    if !is_initialized(&root) {
        return not_initialized(&root, cwd, options, g, out, err);
    }
    let state = env.state_dir_for_serve(err).map_err(io::Error::other)?;
    if !options.quiet { writeln!(out, "Indexing project")?; }
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    let verbose = options.verbose && !options.quiet;
    let build = request_index_build(&state, &root, folder.as_deref(), options.quiet, &mut printer(verbose, g), g, out, err)?;
    if options.quiet { return Ok(i32::from(!build.success)); }
    print_index_result(&index_result_from_build_answer(&build), true, LogStyle::Plain, g, out)?;
    let build = if build.nodes_created == 0 {
        let mut reindex =
            |out: &mut dyn Write| request_index_build(&state, &root, folder.as_deref(), false, &mut printer(verbose, g), g, out, err);
        offer_index_ignored_repos(&root, terminal, LogStyle::Plain, &mut reindex, input, g, out)?.unwrap_or(build)
    } else {
        build
    };
    if !build.success { return Ok(1); }
    writeln!(out, "Done")?;
    Ok(0)
}

/// One build's progress printer: under `verbose`, timestamped lines in seconds from the request; otherwise nothing.
fn printer(verbose: bool, g: &Glyphs) -> impl FnMut(&IndexProgress, f64, &mut dyn Write) -> io::Result<()> + '_ {
    let mut state = (None, -1);
    move |report, elapsed, out| if verbose { verbose_progress(&mut state, elapsed, report, g, out) } else { Ok(()) }
}

/// The not-initialized line, the nearest initialized ancestor or how to initialize `root`, and exit 1.
fn not_initialized(
    root: &Path, cwd: &Path, options: &IndexOptions, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let c = &g.colors;
    writeln!(err, "{} Ting not initialized in {}", c.paint(c.red, g.err), root.display())?;
    let ancestor = resolve_project_path(options.path.as_deref(), cwd);
    if ancestor != root {
        writeln!(out, "{} The nearest initialized project is {} — pass that path to rebuild it, or run \"{PROGRAM_NAME} init\" in {} to index it on its own.",
            c.paint(c.blue, g.info), ancestor.display(), root.display())?;
    } else {
        writeln!(out, "{} Run \"{PROGRAM_NAME} init\" first", c.paint(c.blue, g.info))?;
    }
    Ok(1)
}
