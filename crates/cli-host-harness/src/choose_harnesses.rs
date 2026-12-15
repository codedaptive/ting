//! `choose_harnesses`: which detected harnesses install wires.

use super::detect_harnesses::detect_harnesses;
use super::harness::Harness;
use super::install_env::InstallEnv;
use super::install_options::InstallOptions;
use super::pick_harnesses::pick_harnesses;
use std::io::{BufRead, Write};

/// `--target`'s harnesses that are detected (the others are named on `out` as skipped); else, with `-y` or no
/// terminal, every detected harness; else the picker's choice.
pub fn choose_harnesses(env: &InstallEnv, opts: &InstallOptions, input: &mut dyn BufRead, out: &mut dyn Write) -> Vec<Harness> {
    let detected = detect_harnesses(env);
    if let Some(targets) = &opts.targets {
        let (found, missing): (Vec<Harness>, Vec<Harness>) = targets.iter().copied().partition(|harness| detected.contains(harness));
        if !missing.is_empty() {
            let ids: Vec<&str> = missing.iter().map(|harness| harness.id()).collect();
            let _ = writeln!(out, "skipped {}: not detected in {}", ids.join(", "), env.home.display());
        }
        return found;
    }
    if detected.is_empty() {
        let _ = writeln!(out, "no harness detected ({}); nothing to wire", Harness::ALL.map(Harness::id).join(", "));
        return detected;
    }
    if opts.yes || !env.interactive {
        return detected;
    }
    pick_harnesses(&detected, input, out)
}
