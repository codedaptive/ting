// codechi:test zit
use super::GlobParse;

#[test]
fn cargo_glob_parse_requests_borrow_the_utf16_buffer() {
    let input = [0xd83d, 0xde42];
    let parser = GlobParse::new(&input);
    assert_eq!(parser.input, input);
    assert!(parser.requests.is_empty());
}
