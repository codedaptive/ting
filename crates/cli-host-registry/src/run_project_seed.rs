//! `run_project_seed`: `project seed <path>` (fork `worktree-lifecycle/cli.ts:97-155`, `seedProjectNow`).

use super::print_seed_outcome::print_seed_outcome;
use ::builder_protocol::SeedOutcome;
use ::builder_process::{BuilderClient, BuilderClientOptions};
use cli_support_requests::cli_data_folder;
use cli_support_terminal::Glyphs;
use ::server_host_control::control::request_project_seed;
use ::server_host_proxy::daemon::ServerPaths;
use ::shared_paths::resolve_path;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

/// How long the server's hello may take on each candidate socket (fork `cli-route.ts:105`, `HELLO_TIMEOUT_MS`).
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);

/// Seeds the worktree `path` (resolved against `cwd`) from its nearest indexed sibling worktree and prints the
/// outcome, returning its exit code (`print_seed_outcome`). A path that is not a folder is `No such directory:
/// <path>` on `err` and 1, and nothing is seeded. The seed is in the CLI's data folder (`cli_data_folder`, the raw
/// `CCTING_DIR`; server spec rule 39) and goes through the builder of the server of `state_dir` when one runs and
/// routes it, else through a builder this process starts as `<program> builder`, so the builder's job runner always
/// does the writing.
pub fn run_project_seed(
    state_dir: &Path,
    cwd: &Path,
    path: &str,
    program: Option<&Path>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    let absolute = resolve_path(cwd, Path::new(path));
    if !absolute.is_dir() {
        let _ = writeln!(err, "{} No such directory: {}", colors.paint(colors.red, glyphs.err), absolute.display());
        return 1;
    }
    print_seed_outcome(&seed(state_dir, &absolute, program), &absolute, glyphs, out, err)
}

/// The running server's answer when it routes the seed in `folder`; otherwise the answer of a builder started here,
/// given `CCTING_STATE_DIR=<state_dir>` so it claims this state dir, seeding in the same `folder`, and stopped
/// again when the client drops.
fn seed(state_dir: &Path, absolute: &Path, program: Option<&Path>) -> SeedOutcome {
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    let folder = folder.as_deref();
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, state_dir);
    if let Some(outcome) = paths.and_then(|paths| request_project_seed(&paths, absolute, folder, HELLO_TIMEOUT)) {
        return outcome;
    }
    let Some(program) = program else {
        return SeedOutcome::Failed { message: "the index builder program is not known".into() };
    };
    let mut options = BuilderClientOptions::new(program);
    options.envs.push(("CCTING_STATE_DIR".into(), state_dir.into()));
    BuilderClient::start(options).seed_worktree_in(&absolute.to_string_lossy(), folder)
}
