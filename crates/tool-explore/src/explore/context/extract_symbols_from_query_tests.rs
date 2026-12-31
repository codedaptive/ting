// codechi:test rit
use super::*;
#[test]
fn identifier_patterns_precede_plain_words_and_common_words_drop() {
    let s = extract_symbols_from_query(
        "how does UserService sign_in MAX_RETRIES app.isPackaged undo work",
    )
    .unwrap();
    assert!(s.contains(&"UserService".into()));
    assert!(s.contains(&"sign_in".into()));
    assert!(s.contains(&"MAX_RETRIES".into()));
    assert!(s.contains(&"app.isPackaged".into()));
    assert!(s.contains(&"isPackaged".into()));
    assert!(s.contains(&"undo".into()));
    assert!(!s.contains(&"does".into()));
    assert!(!s.contains(&"work".into()));
    assert_eq!(s.iter().filter(|s| *s == "isPackaged").count(), 1);
}
