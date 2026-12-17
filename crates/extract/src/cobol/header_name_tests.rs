// codechi:test rit
use super::header_name;
use super::test_support::{with_first, PROGRAM};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_a_headers_first_word_without_its_period() {
    assert_eq!(with_first(PROGRAM, "section_header", |h| header_name(h, WalkSource::utf8(PROGRAM))), "MAIN-SECTION");
    assert_eq!(with_first(PROGRAM, "paragraph_header", |h| header_name(h, WalkSource::utf8(PROGRAM))), "0000-MAIN");
}
