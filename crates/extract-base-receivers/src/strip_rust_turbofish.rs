//! A Rust callee path without its turbofish type arguments (f2b04c92 tree-sitter.ts:537-555).

/// `Vec::<u8>::new` calls `Vec::new` and `Store::with_capacity::<u8>` calls `Store::with_capacity`. The arguments'
/// brackets nest (`::<Vec<u8>>`), and the `>` of a `->` closes nothing (`::<fn() -> u8>`).
pub fn strip_rust_turbofish(text: &str) -> String {
    if !text.contains("::<") {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i..].starts_with(&[':', ':', '<']) {
            let mut depth = 0i32;
            let mut j = i + 2;
            while j < chars.len() {
                if chars[j] == '<' {
                    depth += 1;
                } else if chars[j] == '>' && chars[j - 1] != '-' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            i = j + 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}
