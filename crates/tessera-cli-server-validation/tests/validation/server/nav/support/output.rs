use super::*;

/// The language name a file record carries on the wire (`typescript`, `python`).
pub fn language(record: &FileRecord) -> String {
    serde_json::to_value(&record.language).unwrap().as_str().unwrap().to_string()
}

/// All read-only rows of a feature use one indexed tree and server.
pub fn fixture() -> Rc<Project> {
    Project::indexed_once("cli-nav-fixture", FIXTURE_FILES)
}

/// `outcome` with the rest of every stdout line that starts with `Index: ` replaced by `[state]`: the fixture's
/// revision and write count may differ between runs, so a text answer is compared with its `Index:` lines masked.
pub fn masked(outcome: Outcome) -> Outcome {
    let out = outcome
        .out
        .split_inclusive('\n')
        .map(|line| match line.strip_prefix("Index: ") {
            Some(rest) if rest.ends_with('\n') => "Index: [state]\n".to_string(),
            Some(_) => "Index: [state]".to_string(),
            None => line.to_string(),
        })
        .collect();
    Outcome { out, ..outcome }
}

/// `answer` as a text answer of `files` or `query` ends on a fresh index (SPEC-ting-server rule 53): without
/// its trailing newlines, one blank line, then the one layer's `Index:` line, masked as `masked` masks it.
pub fn with_state(answer: &str) -> String {
    format!("{}\n\nIndex: [state]\n", answer.trim_end_matches('\n'))
}

/// The binary with `args` from `cwd`, its machine server (which `explore`, `node` and `suspects` start when none
/// runs) at `state`: no watchdog or watcher, `CCTING_NO_DAEMON` unset (set, it adds a stderr line to routed
/// runs), the glyphs pinned to Unicode, and no colour signal from the environment unless `env` gives one. A
/// caller that lets the binary start a server owns its stop (`ServerStop`, or a `Project`).
pub fn ccting(cwd: &Path, state: &Path, env: &[(&str, &str)], args: &[&str]) -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .env("CCTING_STATE_DIR", state)
        .env_remove("CCTING_NO_DAEMON")
        .env("CCTING_NO_WATCHDOG", "1")
        .env("CCTING_PPID_POLL_MS", "0")
        .env("CCTING_NO_WATCH", "1")
        .env("CCTING_UNICODE", "1")
        .env_remove("CCTING_ASCII")
        .env_remove("CCTING_DIR")
        .env_remove("NO_COLOR")
        .env_remove("FORCE_COLOR")
        .env_remove("CI")
        .envs(env.iter().copied())
        .output()
        .unwrap();
    Outcome {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}
