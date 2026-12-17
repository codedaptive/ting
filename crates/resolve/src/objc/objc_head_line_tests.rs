// codechi:test zut
//! A line read while a class head is open (fork name-matcher.ts:8541-8557).

use super::objc_head_line::objc_head_line;

#[test]
fn zut_the_ivar_block_opens_at_its_brace() {
    let mut open = 0;
    assert_eq!(objc_head_line("  {", false, &mut open), Some(Some(2)));
    assert_eq!(objc_head_line(": OFObject {", true, &mut open), Some(Some(11)));
}

#[test]
fn zut_the_head_goes_on_over_a_protocol_list() {
    let mut open = 0;
    assert_eq!(objc_head_line(": OFHTTPResponse <OFReading,", true, &mut open), None);
    assert_eq!(open, 1);
    assert_eq!(objc_head_line("    OFWriting>", false, &mut open), None);
    assert_eq!(open, 0);
    assert_eq!(objc_head_line("    <OFCopying>", false, &mut open), None);
    assert_eq!(objc_head_line(": OTTestCase", false, &mut open), None);
}

#[test]
fn zut_blank_comment_and_preprocessor_lines_keep_the_head_open() {
    let mut open = 0;
    for line in ["", "   ", "/**", " * @brief A note.", " */", "#if FOO"] {
        assert_eq!(objc_head_line(line, false, &mut open), None, "{line:?}");
    }
}

#[test]
fn zut_other_code_ends_the_head() {
    let mut open = 0;
    assert_eq!(objc_head_line("@property OFArray *cookies;", false, &mut open), Some(None));
    assert_eq!(objc_head_line("- (void)refresh;", false, &mut open), Some(None));
}
