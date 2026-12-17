//! `in_cfg_test_module`: whether a line of Rust source is inside a test-only module; the fork's test-code.ts
//! `inCfgTestModule` (4fdda779).

use std::sync::OnceLock;

use regex::Regex;

/// `#[cfg(test)]`, or `test` as one condition of `#[cfg(all(…))]`; `not(test)` is neither. The `.` of the
/// fork's pattern is written out as the class JavaScript's `.` means: anything but a line terminator.
fn cfg_test() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^#\[cfg\((?:test\)|all\((?:[^\r\n\x{2028}\x{2029}]*,\s*)?test\s*[,)])")
            .expect("a fixed pattern")
    })
}

/// A module declaration that opens its block on its own line. `\w` is written ASCII, as JavaScript reads it.
fn mod_opening() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:pub(?:\([^)]*\))?\s+)?mod\s+[A-Za-z0-9_]+\s*\{").expect("a fixed pattern")
    })
}

/// The index of the line where the brace block opened on line `start` closes; `None` when it never does.
fn block_end(lines: &[&str], start: usize) -> Option<usize> {
    let mut depth = 0i64;
    for (j, text) in lines.iter().enumerate().skip(start) {
        for byte in text.bytes() {
            match byte {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
        }
        if depth <= 0 {
            return Some(j);
        }
    }
    None
}

/// `line` (1-based) is inside a module declared under a test `cfg`: after its header line, up to and including
/// the line that closes it; line 0 is in none. The module's extent is its brace block, counted with comments and
/// the contents of strings and characters blanked, which is as far as a module-level reading needs to go.
pub fn in_cfg_test_module(source: &str, line: u32) -> bool {
    let line = usize::try_from(line).unwrap_or(usize::MAX);
    let blanked = ::strip_comments_rust::blank_rust_code(source);
    let lines: Vec<&str> = blanked.split('\n').collect();
    let mut armed = false;
    let mut i = 0;
    while i < lines.len() && i < line {
        let text = lines[i].trim();
        if cfg_test().is_match(text) {
            armed = true;
        } else if armed && !text.starts_with("#[") && !text.is_empty() {
            armed = false;
            if let Some(j) = mod_opening()
                .is_match(text)
                .then(|| block_end(&lines, i))
                .flatten()
            {
                if line - 1 > i && line - 1 <= j {
                    return true;
                }
                i = j;
            }
        }
        i += 1;
    }
    false
}
