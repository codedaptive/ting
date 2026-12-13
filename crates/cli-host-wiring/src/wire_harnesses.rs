//! `wire_harnesses`: install's skill and MCP steps for the chosen harnesses, and the login service the HTTP entries
//! need.

use cli_host_harness::{choose_harnesses, InstallEnv, InstallMode, InstallOptions, pick_mode};
use super::http_server::http_server;
use super::install_harness::install_harness;
use cli_host_manifest::InstallManifest;
use cli_host_service::{register_service, service_path};
use std::io::{BufRead, Write};
use std::path::Path;

/// Wires each chosen harness, in the mode given or picked; no harness chosen wires nothing. The harnesses and the
/// mode are settled first, so the server (`http_server`: its state dir and its port, picked and recorded when none
/// is, or the note that this OS has no login service) is looked up only when an MCP entry with HTTP headers will be
/// written: a Skill mode, or harnesses none of which has headers (Cursor alone), pick no port and print no note. The
/// MCP entries reach that server over HTTP; for a harness without HTTP headers, without a login service on this OS,
/// or when its state dir or port cannot be had (an error), they run `ours serve --mcp`. When any HTTP entry was
/// written, the login service is registered to run `ours`. Returns every step's errors; a failed step does not stop
/// the others.
pub fn wire_harnesses(
    opts: &InstallOptions,
    env: &InstallEnv,
    ours: &Path,
    manifest: &mut InstallManifest,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Vec<String> {
    let harnesses = choose_harnesses(env, opts, input, out);
    if harnesses.is_empty() {
        return Vec::new();
    }
    let mode = match opts.mode {
        Some(mode) => mode,
        None if opts.yes || !env.interactive => InstallMode::Both,
        None => pick_mode(input, out),
    };
    let mut errors = Vec::new();
    let server = if mode != InstallMode::Skill && harnesses.iter().any(|harness| harness.http_headers().is_some()) {
        http_server(env, ours, out).unwrap_or_else(|message| {
            errors.push(message);
            None
        })
    } else {
        None
    };
    let mut wrote_http = false;
    for harness in harnesses {
        let (failed, wrote) = install_harness(env, harness, (mode, opts.location), ours, server.as_ref().map(|s| s.2), manifest, out);
        errors.extend(failed);
        wrote_http |= wrote;
    }
    if let (true, Some((manager, state, _))) = (wrote_http, server) {
        let path = service_path(manager, &env.home, env.xdg_config_home.as_deref());
        errors.extend(register_service(manager, &path, ours, &state, env.system.as_ref(), manifest, out).err());
    }
    errors
}
