// codechi:test zut
use super::OpenParen;

#[test]
fn compares_by_every_field() {
    let paren = OpenParen { open: 4, call: Some(0), params: false };
    assert_eq!(paren, paren);
    assert_ne!(OpenParen { call: None, ..paren }, paren);
}
