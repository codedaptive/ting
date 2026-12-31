// codechi:test rit
//! The text of a call site. Expected values from fork name-matcher.ts: the window
//! `lines.slice(line - 1, line + 11).join('\n')` over `split(/\r?\n/)` in `cppParenListAfter` (:33130) and
//! `isSwiftStdNameKept` (:7618), the column applied in `cppOpeningParenAfter` (:33139) and by
//! `.slice(Math.max(0, ref.column))` (:7619).

use super::call_site_text::call_site_text;
use ::resolve_base::context::MemoryContext;

fn ctx_with(text: &str) -> MemoryContext {
    let mut c = MemoryContext::default();
    c.add_file("A.swift", text);
    c
}

#[test]
fn zut_reads_from_the_column_of_the_line_with_carriage_returns_dropped() {
    let c = ctx_with("let a = 1\r\nlet x = f(1)\r\nlet y = 2\n");
    assert_eq!(call_site_text("A.swift", 2, 8, &c).as_deref(), Some("f(1)\nlet y = 2\n"));
}

#[test]
fn zut_takes_at_most_twelve_lines() {
    let lines: Vec<String> = (1..=15).map(|i| format!("l{i}")).collect();
    let c = ctx_with(&lines.join("\n"));
    assert_eq!(
        call_site_text("A.swift", 2, 0, &c).as_deref(),
        Some("l2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\nl11\nl12\nl13")
    );
}

#[test]
fn zut_a_column_past_the_end_reads_nothing() {
    let c = ctx_with("ab\ncd");
    assert_eq!(call_site_text("A.swift", 2, 40, &c).as_deref(), Some(""));
}

#[test]
fn zut_contract_utf16_column_after_a_bmp_character() {
    let c = ctx_with("aé(b)");
    assert_eq!(call_site_text("A.swift", 1, 2, &c).as_deref(), Some("(b)"));
}

#[test]
fn zut_contract_utf16_column_inside_a_surrogate_pair_moves_back() {
    // Rust moves back to the character boundary; the fork would yield a lone surrogate.
    let c = ctx_with("a😀(b)");
    assert_eq!(call_site_text("A.swift", 1, 2, &c).as_deref(), Some("😀(b)"));
}

#[test]
fn zut_contract_utf16_column_after_non_ascii_prefix() {
    let c = ctx_with("let s = \"漢漢\"; xs.sorted(limit: 1)");
    assert_eq!(call_site_text("A.swift", 1, 14, &c).as_deref(), Some("xs.sorted(limit: 1)"));
}

#[test]
fn zut_an_unreadable_file_reads_nothing() {
    let c = ctx_with("x");
    assert_eq!(call_site_text("B.swift", 1, 0, &c), None);
}
