use tool_node_file::numbered_file_text;

const DEPS: &str = "no other indexed file depends on it";

#[test]
fn test_file_markers_apply_to_full_and_past_end_views() {
    for (path, marked) in [
        ("tests/devtools.test.tsx", true),
        ("src/run_test.go", true),
        ("src/latest.kt", false),
        ("src/lib.rs", false),
    ] {
        for offset in [None, Some(9.0)] {
            let text = numbered_file_text(path, "a\nb", 1, DEPS, offset, None);
            assert_eq!(text.starts_with(&format!("**{path}** · test file")), marked, "{text}");
        }
    }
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
fn past_end_offsets_keep_javascript_number_spelling() {
    for (offset, label) in [(f64::INFINITY, "Infinity"), (1e300, "1e+300")] {
        let text = numbered_file_text("a.rs", "x\ny", 0, DEPS, Some(offset), None);
        assert!(text.contains(&format!("offset {label} is past the end")), "{text}");
    }
}

#[test]
fn the_character_budget_cuts_the_read_but_never_to_nothing() {
    let content = "y".repeat(30_000) + "\n" + &"z".repeat(30_000);
    let text = numbered_file_text("big.rs", &content, 0, DEPS, None, None);
    assert!(text.contains("\n\n1\tyyy"));
    assert!(!text.contains("2\tzzz"));
    assert!(text.ends_with(
        "(lines 1–1 of 2 — pass `offset`/`limit` for another range, or `node <symbol>` for one symbol in full)"
    ));
    let one = numbered_file_text("big.rs", &"w".repeat(50_000), 0, DEPS, None, None);
    assert!(one.ends_with(&"w".repeat(10)));
}
