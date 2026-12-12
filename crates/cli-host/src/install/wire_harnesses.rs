use super::{
    choose_harnesses::choose_harnesses, http_server::http_server, install_env::InstallEnv, install_harness::install_harness,
    install_manifest::InstallManifest, install_mode::InstallMode, install_options::InstallOptions, pick_mode::pick_mode,
    service::{register_service, service_path},
};
use std::io::{BufRead, Write};
use std::path::Path;

pub(super) fn wire_harnesses(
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
