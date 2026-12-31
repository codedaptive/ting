// codechi:test zut
use super::hit_text::hit_text;

#[test]
fn trims_js_whitespace_and_the_terminal_newline() {
    assert_eq!(
        hit_text("\u{feff}  hello  \r\n".as_bytes()),
        ("hello".into(), None)
    );
}

#[test]
fn truncates_by_utf16_units_at_a_pair_boundary() {
    let line = format!("{}😀after", "x".repeat(158));
    assert_eq!(
        hit_text(line.as_bytes()),
        (format!("{}😀", "x".repeat(158)), None)
    );
}

#[test]
fn retains_the_high_surrogate_when_the_cut_splits_a_pair() {
    let line = format!("{}😀after", "x".repeat(159));
    assert_eq!(hit_text(line.as_bytes()), ("x".repeat(159), Some(0xd83d)));
}
