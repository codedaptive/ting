// codechi:test zut
use super::without_comments;

fn strip(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(&without_comments(&units))
}

#[test]
fn turns_each_comment_to_one_space() {
    assert_eq!(strip("a /* x\n y */ b // z\nc"), "a   b  \nc");
    assert_eq!(strip("int"), "int");
}
