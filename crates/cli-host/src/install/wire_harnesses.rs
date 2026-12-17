//! Wire installed MCP clients through the relay so the first call can start the server.

use super::{
    choose_harnesses::choose_harnesses, install_env::InstallEnv, install_harness::install_harness,
    install_manifest::InstallManifest, install_mode::InstallMode, install_options::InstallOptions, pick_mode::pick_mode,
};
use std::io::{BufRead, Write};
use std::path::Path;

/// Collect errors from each harness without stopping the others.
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
    for harness in harnesses {
        let (failed, _) = install_harness(env, harness, (mode, opts.location), ours, None, manifest, out);
        errors.extend(failed);
    }
    errors
}
