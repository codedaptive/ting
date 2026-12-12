use super::{
    harness::Harness, install_env::InstallEnv, install_location::InstallLocation, install_manifest::InstallManifest,
    install_mode::InstallMode, mcp_wiring::McpWiring, wire_json_mcp::wire_json_mcp, wire_toml_mcp::wire_toml_mcp,
    wire_grok_mcp::wire_grok_mcp, write_skill::write_skill,
};
use std::io::Write;
use std::path::Path;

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
    if mode == InstallMode::Skill {
        return (errors, false);
    }
    if harness == Harness::Grok {
        errors.extend(wire_grok_mcp(env, ours, manifest, out).err());
        return (errors, false);
    }
    let path = harness.mcp_path(&env.home, &env.cwd, location);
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
    (errors, wrote_http)
}
