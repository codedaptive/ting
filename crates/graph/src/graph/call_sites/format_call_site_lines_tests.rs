// codechi:test zut
use crate::graph::call_sites::format_call_site_lines;

#[test]
fn call_site_format_shows_all_lines_within_the_limit() {
    assert_eq!(format_call_site_lines(&[9, 10, 14], 3), "9, 10, 14");
}

#[test]
fn call_site_format_shows_the_remainder_past_the_limit() {
    assert_eq!(
        format_call_site_lines(&[9, 10, 14, 15, 16, 17, 18, 19, 20, 21], 3),
        "9, 10, 14, +7 more"
    );
}

#[test]
fn call_site_format_caps_the_forks_busy_caller() {
    let lines: Vec<u32> = (4..=33).collect();
    assert_eq!(
        format_call_site_lines(&lines, 10),
        "4, 5, 6, 7, 8, 9, 10, 11, 12, 13, +20 more"
    );
    assert_eq!(format_call_site_lines(&lines, 3), "4, 5, 6, +27 more");
}

#[test]
fn call_site_format_handles_empty_and_zero_limit() {
    assert_eq!(format_call_site_lines(&[], 3), "");
    assert_eq!(format_call_site_lines(&[9, 10, 14], 0), ", +3 more");
}
