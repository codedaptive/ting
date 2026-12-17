// codechi:test zut
use super::truncate_output::truncate_output;

#[test]
fn text_within_the_limit_is_unchanged() {
    let text = "a\n".repeat(7_500);
    assert_eq!(truncate_output(&text), text);
}

#[test]
fn long_text_is_cut_at_its_last_newline_past_eighty_percent() {
    let line = format!("{}\n", "x".repeat(99));
    let text = line.repeat(200);
    let out = truncate_output(&text);
    assert_eq!(
        out,
        format!("{}\n\n... (output truncated)", &text[..14_999])
    );
}

#[test]
fn without_a_late_newline_the_cut_is_at_the_limit() {
    let text = format!("{}\n{}", "a".repeat(100), "b".repeat(20_000));
    let out = truncate_output(&text);
    assert_eq!(
        out,
        format!("{}\n\n... (output truncated)", &text[..15_000])
    );
}

#[test]
fn the_limit_counts_utf16_units_and_keeps_a_pair_whole() {
    let text = "é".repeat(15_001);
    assert_eq!(
        truncate_output(&text),
        format!("{}\n\n... (output truncated)", "é".repeat(15_000))
    );
    let text = format!("{}{}", "a".repeat(14_999), "😀".repeat(10));
    assert_eq!(
        truncate_output(&text),
        format!("{}😀\n\n... (output truncated)", "a".repeat(14_999))
    );
}

#[test]
fn the_cap_and_the_eighty_percent_threshold_are_the_forks() {
    let marker = "\n\n... (output truncated)";
    let rows = [
        (
            "a newline at 12,000 is not past 80%: cut at 15,000",
            format!("{}\n{}", "a".repeat(12_000), "b".repeat(3_000)),
            format!("{}\n{}{marker}", "a".repeat(12_000), "b".repeat(2_999)),
        ),
        (
            "a newline at 12,001 is past 80%: cut there",
            format!("{}\n{}", "a".repeat(12_001), "b".repeat(2_999)),
            format!("{}{marker}", "a".repeat(12_001)),
        ),
    ];
    for (name, text, expected) in rows {
        assert_eq!(truncate_output(&text), expected, "{name}");
    }
}
