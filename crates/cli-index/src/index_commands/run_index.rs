use ::cli_support::effective_home;
use ::cli_support::index_commands::resolve_project_path;
use crate::index_support::{index_result_from_build_answer, print_index_result, verbose_progress};
use crate::index_support::{IndexOptions, LogStyle};
use ::cli_support::{cli_data_folder, write_building_answer, Glyphs};
use ::cli_support::ServeEnv;
use super::{offer_index_ignored_repos, reindex_build, request_index_build};
use ::server_host::control::WriteAnswer;
use ::shared::unsafe_index_root_reason;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
use ::index::IndexProgress;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

pub(crate) fn run_index(
    cwd: &Path, options: &IndexOptions, terminal: bool, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let c = &g.colors;
    let root: PathBuf = match options.path.as_deref().filter(|p| !p.is_empty()) {
        Some(path) => resolve_path(cwd, Path::new(path)),
        None => resolve_project_path(None, cwd),
    };
    if let Some(guidance) = ::server_core::protocol::lineage_guidance_over(&root) {
        return ::cli_support::write_lineage_guidance(&guidance, false, out);
    }
    if let Some(reason) = unsafe_index_root_reason(&root, effective_home(env).as_deref()).filter(|_| !options.force) {
        writeln!(err, "{} Refusing to index {} — it looks like {reason}. Pass --force to override.", c.paint(c.red, g.err), root.display())?;
        return Ok(1);
    }
    let state = env.state_dir_for_serve(err);
    if !is_initialized(&root) && !state.as_ref().is_ok_and(|dir| ::builder::registry::project_layer_of(dir, &root).is_some()) {
        return not_initialized(&root, cwd, options, g, out, err);
    }
    let state = state.map_err(io::Error::other)?;
    if !options.quiet { writeln!(out, "Indexing project")?; }
    let faults = ::cli_support::process_fault_log(env.fault_log.as_deref(), &state);
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    let verbose = options.verbose && !options.quiet;
    let build = match request_index_build(
        &state, faults.as_ref(), &root, folder.as_deref(), options.quiet, &mut printer(verbose, g), g, out, err,
    )? {
        WriteAnswer::Done(build) => build,
        WriteAnswer::Guidance(guidance) => return writeln!(out, "{guidance}").map(|()| 1),
        WriteAnswer::Building(_) if options.quiet => return Ok(0),
        WriteAnswer::Building(place) => return write_building_answer(&root, place, false, out),
    };
    if options.quiet { return Ok(i32::from(!build.success)); }
    print_index_result(&index_result_from_build_answer(&build), true, LogStyle::Plain, g, out)?;
    let build = if build.nodes_created == 0 {
        let mut reindex =
            |out: &mut dyn Write| reindex_build(&state, faults.as_ref(), &root, folder.as_deref(), &mut printer(verbose, g), g, out, err);
        match offer_index_ignored_repos(&root, terminal, LogStyle::Plain, &mut reindex, input, g, out)? {
            Some(Err(guidance)) => return ::cli_support::write_lineage_guidance(&guidance, false, out),
            Some(Ok(rebuilt)) => rebuilt,
            None => build,
        }
    } else {
        build
    };
    if !build.success { return Ok(1); }
    writeln!(out, "Done")?;
    Ok(0)
}

fn printer(verbose: bool, g: &Glyphs) -> impl FnMut(&IndexProgress, f64, &mut dyn Write) -> io::Result<()> + '_ {
    let mut state = (None, -1);
    move |report, elapsed, out| if verbose { verbose_progress(&mut state, elapsed, report, g, out) } else { Ok(()) }
}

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
