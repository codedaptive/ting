// codechi:test zut
//! Ruby: `#` comments and `=begin`/`=end` blocks.

use super::strip_ruby::strip_ruby;

#[test]
fn begin_at_a_line_start_and_an_indented_end() {
    assert_eq!(strip_ruby("=begin\nx\n  =end\ny"), "      \n \n      \ny");
}

#[test]
fn the_rest_of_the_end_line_goes_too() {
    assert_eq!(
        strip_ruby("=begin\n=end trailing\nz"),
        "      \n             \nz"
    );
}

#[test]
fn a_begin_after_code_is_not_a_block() {
    assert_eq!(strip_ruby("a =begin\n"), "a =begin\n");
}

#[test]
fn a_hash_in_a_string_stays() {
    assert_eq!(strip_ruby("x = \"#a\" # b"), "x = \"#a\"    ");
}

#[test]
fn a_begin_after_a_block_ending_at_the_text_end() {
    assert_eq!(strip_ruby("=begin\nx"), "      \n ");
}
