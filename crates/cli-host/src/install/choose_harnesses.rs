use super::{
    detect_harnesses::detect_harnesses, harness::Harness, install_env::InstallEnv, install_options::InstallOptions,
    pick_harnesses::pick_harnesses,
};
use std::io::{BufRead, Write};

pub(super) fn choose_harnesses(env: &InstallEnv, opts: &InstallOptions, input: &mut dyn BufRead, out: &mut dyn Write) -> Vec<Harness> {
    let detected = detect_harnesses(&env.home, env.path.as_deref());
    if let Some(targets) = &opts.targets {
        let (found, missing): (Vec<Harness>, Vec<Harness>) = targets.iter().copied().partition(|harness| detected.contains(harness));
        if !missing.is_empty() {
            let ids: Vec<&str> = missing.iter().map(|harness| harness.id()).collect();
            let _ = writeln!(out, "skipped {}: not detected in {}", ids.join(", "), env.home.display());
        }
        return found;
    }
    if detected.is_empty() {
        let _ = writeln!(out, "no harness detected (claude, codex, grok); nothing to wire");
        return detected;
    }
    if opts.yes {
        return detected;
    }
    if !env.interactive {
        let ids: Vec<&str> = detected.iter().map(|harness| harness.id()).collect();
        let _ = writeln!(out, "detected: {}", ids.join(", "));
        let _ = writeln!(out, "run with -y to wire them");
        return Vec::new();
    }
    pick_harnesses(&detected, input, out)
}
