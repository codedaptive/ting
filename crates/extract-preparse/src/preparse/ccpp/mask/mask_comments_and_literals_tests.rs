// codechi:test zut
use super::mask_comments_and_literals;

#[test]
fn turns_comments_and_literals_to_spaces_keeping_line_endings() {
    let units: Vec<u16> = "int a; // é\r\nchar *s = \"x{\";".encode_utf16().collect();
    let out = String::from_utf16_lossy(&mask_comments_and_literals(&units));
    assert_eq!(out, format!("int a;{}\r\nchar *s ={};", " ".repeat(5), " ".repeat(5)));
    assert_eq!(out.encode_utf16().count(), units.len());
}
