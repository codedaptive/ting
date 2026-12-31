// codechi:test zut
use super::collapse;

#[test]
fn zut_whitespace_runs_become_one_space_and_the_ends_are_trimmed() {
    assert_eq!(collapse("  MOVE   A\n           TO B.\t "), "MOVE A TO B.");
    assert_eq!(collapse("\u{a0}X\u{3000}\u{feff}Y\u{feff}"), "X Y");
    assert_eq!(collapse(" \n "), "");
}

#[test]
fn zut_the_next_line_character_is_not_whitespace() {
    assert_eq!(collapse("A\u{85}B"), "A\u{85}B");
}

#[test]
fn zut_past_120_units_it_keeps_119_and_an_ellipsis() {
    let exactly = "A".repeat(120);
    assert_eq!(collapse(&exactly), exactly);
    let over = format!("{}BC", "A".repeat(119));
    assert_eq!(collapse(&over), format!("{}…", "A".repeat(119)));
}
