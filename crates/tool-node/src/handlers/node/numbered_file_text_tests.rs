// codechi:test zut
use super::numbered_file_text::numbered_file_text;

const DEPS: &str = "no other indexed file depends on it";

#[test]
fn test_path_header_has_test_file_label() {
    assert_eq!(
        numbered_file_text("tests/devtools.test.tsx", "a\nb", 1, DEPS, None, None),
        "**tests/devtools.test.tsx** · test file — 2 lines, 1 symbol · no other indexed file depends on it\n\n1\ta\n2\tb"
    );
}

#[test]
fn test_path_past_end_header_has_test_file_label() {
    assert_eq!(
        numbered_file_text("tests/devtools.test.tsx", "a\nb", 1, DEPS, Some(9.0), None),
        "**tests/devtools.test.tsx** · test file has 2 lines — offset 9 is past the end. no other indexed file depends on it"
    );
}

#[test]
fn the_whole_file_has_no_range_line_and_a_window_has_one() {
    assert_eq!(
        numbered_file_text("a.rs", "x\ny\n", 1, DEPS, None, None),
        format!("**a.rs** — 3 lines, 1 symbol · {DEPS}\n\n1\tx\n2\ty\n3\t")
    );
    assert_eq!(
        numbered_file_text("a.rs", "x\ny\n", 2, DEPS, Some(2.0), Some(1)),
        format!("**a.rs** — 3 lines, 2 symbols · {DEPS}\n\n2\ty\n\n(lines 2–2 of 3 — pass `offset`/`limit` for another range, or `node <symbol>` for one symbol in full)")
    );
    assert_eq!(
        numbered_file_text("a.rs", "x", 0, DEPS, Some(5.0), None),
        format!("**a.rs** has 1 line — offset 5 is past the end. {DEPS}")
    );
}

#[test]
fn infinite_offset_is_printed_as_js_number() {
    assert_eq!(numbered_file_text("a.rs", "x\ny", 0, DEPS, Some(f64::INFINITY), None),
        format!("**a.rs** has 2 lines — offset Infinity is past the end. {DEPS}"));
}

#[test]
fn huge_offset_is_printed_as_js_number() {
    assert_eq!(numbered_file_text("a.rs", "x\ny", 0, DEPS, Some(1e300), None),
        format!("**a.rs** has 2 lines — offset 1e+300 is past the end. {DEPS}"));
}

#[test]
fn the_character_budget_cuts_the_read_but_never_to_nothing() {
    let content = "y".repeat(30_000) + "\n" + &"z".repeat(30_000);
    let text = numbered_file_text("big.rs", &content, 0, DEPS, None, None);
    assert!(text.contains("\n\n1\tyyy"));
    assert!(!text.contains("2\tzzz"));
    assert!(text.ends_with("(lines 1–1 of 2 — pass `offset`/`limit` for another range, or `node <symbol>` for one symbol in full)"));
    let one = numbered_file_text("big.rs", &"w".repeat(50_000), 0, DEPS, None, None);
    assert!(one.ends_with(&"w".repeat(10)));
}
