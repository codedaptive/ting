// codechi:test zut
use super::new_session_id;

#[test]
fn ids_are_32_lowercase_hex_characters_and_differ() {
    let ids = [new_session_id().unwrap(), new_session_id().unwrap()];
    for id in &ids {
        assert_eq!(id.len(), 32, "{id}");
        assert!(id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "{id}");
    }
    assert_ne!(ids[0], ids[1]);
}
