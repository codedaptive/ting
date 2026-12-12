use super::{
    install_env::InstallEnv, install_manifest::InstallManifest, install_options::InstallOptions,
    load_manifest::load_manifest, parse_install_args::parse_install_args, place_binary::place_binary,
    retire_unplaced_items::retire_unplaced_items, wire_harnesses::wire_harnesses,
};
use std::io::{BufRead, Write};
use std::path::Path;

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
    let path = ::server_host::daemon::default_state_dir(env.xdg_state_home.as_deref(), &env.home).join("install.json");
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
    errors.extend(retire_unplaced_items(manifest, placed.as_deref(), env.system.as_ref(), env.path.as_deref(), out).err());
    errors
}

fn path_note(env: &InstallEnv, out: &mut dyn Write) {
    let bin = env.home.join(".local/bin");
    if !env.path.as_deref().unwrap_or("").split(':').any(|dir| Path::new(dir) == bin) {
        let _ = writeln!(out, "note: {} is not on your PATH; add it to PATH to run the placed command", bin.display());
    }
}

fn usage() -> String {
    let program = shared::PROGRAM_NAME;
    format!(
        "Usage: {program} install [options]\n\n\
         Places the binary in ~/.local/bin, and wires it into the agent harnesses found.\n\
         An HTTP entry reaches the one server on 127.0.0.1; when install writes one on macOS or Linux it registers\n\
         a login service that keeps the server running (check it: {program} daemon). Grok Build's entry (added with `grok mcp add`),\n\
         and every entry on Windows, runs `{program} serve --mcp`.\n\n\
         Options:\n\
         \x20 --target <list>      harnesses to wire, comma-separated: claude, codex, grok (default: pick)\n\
         \x20 --mode <mode>        skill, mcp or both (default: ask; both with -y or no terminal)\n\
         \x20 --location <where>   global (home) or local (this project, for Claude); default global\n\
         \x20 --no-place           use the running binary where it is; do not copy it to ~/.local/bin\n\
         \x20 -y, --yes            no prompts: every detected harness, mode both\n\
         \x20 -h, --help           show this help\n"
    )
}
