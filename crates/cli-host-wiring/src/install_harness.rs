//! `install_harness`: write the skill and wire the MCP entry for one harness, as the mode asks.

use cli_host_harness::{Harness, InstallEnv, InstallLocation, InstallMode};
use cli_install_data::McpWiring;
use cli_host_manifest::InstallManifest;
use cli_host_config::{wire_json_mcp, wire_toml_mcp};
use cli_host_files::write_skill;
use std::io::Write;
use std::path::Path;

/// Runs the skill step (Skill or Both) and the MCP step (Mcp or Both) for `harness`. The MCP entry reaches the
/// server at `http://127.0.0.1:<port>/mcp`, sending the harness's `http_headers`, when `port` is given and the harness
/// has headers; else it runs `ours serve --mcp`. Returns the steps' errors (a failed step does not stop the other)
/// and whether an HTTP entry was written.
pub(super) fn install_harness(
    env: &InstallEnv,
    harness: Harness,
    (mode, location): (InstallMode, InstallLocation),
    ours: &Path,
    port: Option<u16>,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> (Vec<String>, bool) {
    let mut errors = Vec::new();
    let mut wrote_http = false;
    if mode != InstallMode::Mcp {
        let path = harness.skill_path(&env.home, &env.cwd, location);
        errors.extend(write_skill(&path, harness, manifest, out).err());
    }
    if mode != InstallMode::Skill {
        let Some(path) = harness.mcp_path(&env.home, &env.cwd, location) else {
            errors.extend(super::grok::wire_grok(env, ours, manifest, out).err());
            return (errors, false);
        };
        let http = port.zip(harness.http_headers());
        let wiring = match http {
            Some((port, _)) => McpWiring::Http { url: format!("http://127.0.0.1:{port}/mcp") },
            None => McpWiring::Stdio { command: ours.display().to_string() },
        };
        let headers = http.as_ref().map_or(&[][..], |(_, headers)| &headers[..]);
        let wire = if harness == Harness::Codex { wire_toml_mcp } else { wire_json_mcp };
        match wire(harness, &path, &wiring, headers, manifest, out) {
            Ok(wrote) => wrote_http = wrote && http.is_some(),
            Err(error) => errors.push(error),
        }
    }
    (errors, wrote_http)
}
