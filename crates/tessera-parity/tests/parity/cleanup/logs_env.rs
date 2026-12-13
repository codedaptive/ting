//! The environment of a tool-log run: the harness's folders and corpus (base_env), the adversary the wrapper applies
//! (empty for plain logs), the outside link target, and the cleanup-only preload for deterministic copy/proof faults.
use std::path::Path;

use crate::cleanup::{base_env, set_var};

pub fn logs_env(root: &Path, corpus_commit: &str, adversary: &str) -> Vec<(String, String)> {
    let mut env = base_env(root, corpus_commit);
    set_var(&mut env, "LOGS_ADVERSARY", adversary);
    set_var(
        &mut env,
        "LOGS_OUTSIDE",
        &root.join("outside").display().to_string(),
    );
    if matches!(adversary, "copy-failure" | "copy-tamper") {
        set_var(
            &mut env,
            "NODE_OPTIONS",
            &format!(
                "--require={}",
                root.join("crates/tessera-parity/tests/parity/tool/logs_archive_fault.cjs")
                    .display()
            ),
        );
    }
    env
}
