// codechi:test zut
use super::PrevToken;

#[test]
fn variants_are_distinct() {
    assert_eq!(PrevToken::Start, PrevToken::Start);
    assert_ne!(PrevToken::Operand, PrevToken::Dot);
    assert_ne!(PrevToken::New, PrevToken::Decl);
}
