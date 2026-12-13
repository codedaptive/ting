//! `rust_impl_line_at`: the `impl` or `trait` header at or above a line.

use std::sync::OnceLock;

use regex::Regex;

use resolve_rust_context::rust_lines_of;
use resolve_rust_context::RustCx;

fn header_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:impl|trait)\b")
            .expect("literal regex")
    })
}

/// The 1-based line of the nearest `impl` / `trait` header at or above `line` of `file_path`, 0 for none (the fork's
/// `rustImplLineAt`): read from the lines alone, so a header far above, past a closed block, still counts.
pub fn rust_impl_line_at(file_path: &str, line: u32, cx: RustCx) -> u32 {
    let Some(lines) = rust_lines_of(file_path, cx) else {
        return 0;
    };
    let top = (line as usize).min(lines.len());
    (0..top)
        .rev()
        .find(|&i| header_re().is_match(&lines[i]))
        .map_or(0, |i| i as u32 + 1)
}
