//! The SQLite the FTS5 oracle runs on: the system `sqlite3` shell, a process outside the workspace. The SQLite the
//! crates link is built without FTS5, so the oracle cannot use it. Values cross the process boundary as hex, so text
//! and scores come back bit-exact.

use std::io::Write;
use std::process::{Command, Stdio};

/// The oracle's sqlite3 shell. It must have FTS5 and the shell's `ieee754_to_blob`.
pub const SQLITE3: &str = "/usr/bin/sqlite3";

/// Run `script` on the database file `db` through `SQLITE3` (`-bail`, list mode, `|` between fields) and return its
/// output lines, or the error text it printed on a non-zero exit.
pub fn run_sqlite3(db: &str, script: &str) -> Result<Vec<String>, String> {
    let mut child = Command::new(SQLITE3)
        .args([
            "-bail",
            "-batch",
            "-noheader",
            "-list",
            "-separator",
            "|",
            db,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| {
            panic!(
                "cannot run {SQLITE3} ({e}): the FTS5 oracle needs an FTS5-capable sqlite3 there"
            )
        });
    let mut stdin = child.stdin.take().expect("sqlite3 stdin");
    // With -bail the shell exits at the first error and may close stdin before the script is all written; its stderr
    // then says why, so a failed write is not the error to report.
    let _ = stdin.write_all(script.as_bytes());
    drop(stdin);
    let out = child.wait_with_output().expect("wait for sqlite3");
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let stdout = String::from_utf8(out.stdout).expect("sqlite3 output is UTF-8");
    Ok(stdout.lines().map(String::from).collect())
}

/// `value` as a SQL literal: `NULL`, or the text's UTF-8 bytes as a blob cast to TEXT, so every code point goes in
/// as it is.
pub fn sql_text(value: Option<&str>) -> String {
    match value {
        None => "NULL".to_string(),
        Some(text) => {
            let hex: String = text.bytes().map(|b| format!("{b:02X}")).collect();
            format!("CAST(X'{hex}' AS TEXT)")
        }
    }
}

/// The bytes of a `hex(...)` field.
pub fn hex_bytes(field: &str) -> Vec<u8> {
    (0..field.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&field[i..i + 2], 16).expect("a hex byte"))
        .collect()
}

/// The text of a `hex(...)` field.
pub fn hex_text(field: &str) -> String {
    String::from_utf8(hex_bytes(field)).expect("UTF-8 text")
}

/// The f64 of a `hex(ieee754_to_blob(...))` field (8 bytes, big-endian), or `None` when the field is not 16 hex
/// digits.
pub fn hex_f64(field: &str) -> Option<f64> {
    if field.len() != 16 {
        return None;
    }
    u64::from_str_radix(field, 16).ok().map(f64::from_bits)
}
