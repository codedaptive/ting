//! `rust_impl_header_line`: the `impl` header line above a Rust method, if it sits in one.

use std::sync::OnceLock;

use regex::Regex;

fn re(i: usize) -> &'static Regex {
    static RES: OnceLock<[Regex; 2]> = OnceLock::new();
    &RES.get_or_init(|| {
        [
            r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?impl\b",
            r"^(?:pub(?:\([^)]*\))?\s+)?(?:fn|struct|enum|mod|trait|const|static|type)\b",
        ]
        .map(|p| Regex::new(p).expect("literal regex"))
    })[i]
}

/// The 0-based index of the nearest `impl` header line above the 1-based line `start_line` of `lines` (the scan of the
/// fork's `isRustTraitImplMethod` and `rustTraitImplHeader`); `None` when a top-level item (an unindented `fn`,
/// `struct`, `mod`, …) comes first, which means the method is in no `impl`.
pub fn rust_impl_header_line(lines: &[String], start_line: u32) -> Option<usize> {
    let top = (start_line as usize).saturating_sub(1).min(lines.len());
    for i in (0..top).rev() {
        if re(0).is_match(&lines[i]) {
            return Some(i);
        }
        if re(1).is_match(&lines[i]) {
            return None;
        }
    }
    None
}
