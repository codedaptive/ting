// codechi:test zut
use super::blank_ranges::blank_ranges;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn turns_each_range_to_spaces() {
    // 4fdda779 jsx-code.ts:120: one space per char.
    assert_eq!(blank_ranges(&chars("abcdef"), &[1, 3, 4, 5]), "a  d f");
}

#[test]
fn keeps_line_breaks_inside_a_range() {
    // 4fdda779 jsx-code.ts:120: `text.replace(/[^\r\n]/g, ' ')`.
    assert_eq!(blank_ranges(&chars("ab\r\ncd"), &[0, 6]), "  \r\n  ");
}

#[test]
fn skips_a_range_starting_before_the_last_end() {
    // 4fdda779 jsx-code.ts:117: `if (start < from) continue`.
    assert_eq!(blank_ranges(&chars("abcdef"), &[2, 4, 1, 6]), "ab  ef");
}

#[test]
fn no_ranges_gives_the_source() {
    // 4fdda779 jsx-code.ts:111
    assert_eq!(blank_ranges(&chars("a<b/>"), &[]), "a<b/>");
}
