//! `install`: place the binary and wire the chosen harnesses.

use cli_host_harness::{InstallEnv, InstallOptions, parse_install_args};
use cli_host_manifest::{InstallManifest, load_manifest};
use cli_host_files::{place_binary, retire_unplaced_items};
use cli_host_wiring::wire_harnesses;
use std::io::{BufRead, Write};
use std::path::Path;

/// Places the binary at `~/.local/bin/{PROGRAM_NAME}`, the skill files and the MCP entries, recording each in the
/// install manifest (`install.json` in `default_state_dir`, which `CCTING_STATE_DIR` does not move) as it goes, and
/// says each step on `out`; a step that finds the target taken, or is told to skip, says so and places nothing. The
/// MCP entries reach the one server over HTTP at `127.0.0.1` on its recorded port, in the server's state dir
/// (`CCTING_STATE_DIR`, else `default_state_dir`); an install that writes one
/// also registers the login service that runs that server (a launchd LaunchAgent on macOS, a systemd user unit on
/// Linux), stopping a detached server first. On an OS without a login service (Windows) the entries run the binary's
/// `serve --mcp`, and install says so. Grok Build's entry runs `serve --mcp` on every OS, as its config cannot fill
/// `${PWD}`. Last, it removes as uninstall would (`retire_unplaced_items`) the recorded
/// links, and a recorded binary at another path when this install placed the binary and no recorded MCP entry or
/// login service runs it: last, so the binary being copied from is still there to copy and entries rewired in this
/// run no longer hold the old one. Never replaces or removes what install did not place, nor what changed since it
/// placed it. Returns 1 for an argument error, an unreadable manifest, or when any step failed (each `error: ` on
/// `err`; the other steps still run); else 0.
pub fn install_command(
    args: &[String],
    env: &InstallEnv,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let opts = match parse_install_args(args) {
        Ok(opts) => opts,
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    if opts.help {
        let _ = write!(out, "{}", usage());
        return 0;
    }
    let path = ::ccsrv_daemon::default_state_dir(&::server_host_proxy::daemon::TING, env.xdg_state_home.as_deref(), &env.home).join("install.json");
    let mut manifest = match load_manifest(&path) {
        Ok(manifest) => manifest.unwrap_or(InstallManifest { path, items: Vec::new() }),
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    let errors = run(&opts, env, &mut manifest, input, out);
    for message in &errors {
        let _ = writeln!(err, "error: {message}");
    }
    i32::from(!errors.is_empty())
}

fn run(opts: &InstallOptions, env: &InstallEnv, manifest: &mut InstallManifest, input: &mut dyn BufRead, out: &mut dyn Write) -> Vec<String> {
    let mut errors = Vec::new();
    let placed = place_binary(env, opts.no_place, manifest, out).unwrap_or_else(|message| {
        errors.push(message);
        None
    });
    let ours = placed.clone().unwrap_or_else(|| env.current_exe.clone());
    path_note(env, out);
    errors.extend(wire_harnesses(opts, env, &ours, manifest, input, out));
    errors.extend(retire_unplaced_items(manifest, placed.as_deref(), out).err());
    errors
}

/// Says when `~/.local/bin` is not on PATH, as mootx01 does, since the binary is placed there.
fn path_note(env: &InstallEnv, out: &mut dyn Write) {
    let bin = env.home.join(".local/bin");
    if !env.path.as_deref().unwrap_or("").split(':').any(|dir| Path::new(dir) == bin) {
        let _ = writeln!(out, "note: {} is not on your PATH; add it to PATH to run the placed command", bin.display());
    }
}

fn usage() -> String {
    let program = shared::PROGRAM_NAME;
    let targets = cli_host_harness::Harness::ALL.map(cli_host_harness::Harness::id).join(", ");
    format!(
        "Usage: {program} install [options]\n\n\
         Places the binary in ~/.local/bin, and wires it into the agent harnesses found.\n\
         An HTTP entry reaches the one server on 127.0.0.1; when install writes one on macOS or Linux it registers\n\
         a login service that keeps the server running (check it: {program} daemon). Grok Build's entry, and every\n\
         entry on Windows, runs `{program} serve --mcp`.\n\n\
         Options:\n\
         \x20 --target <list>      harnesses to wire, comma-separated: {targets} (default: pick)\n\
         \x20 --mode <mode>        skill, mcp or both (default: ask; both with -y or no terminal)\n\
         \x20 --location <where>   global (home) or local (this project, for Claude); default global\n\
         \x20 --no-place           use the running binary where it is; do not copy it to ~/.local/bin\n\
         \x20 -y, --yes            no prompts: every detected harness, mode both\n\
         \x20 -h, --help           show this help\n"
    )
}
