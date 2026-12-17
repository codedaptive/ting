// codechi:test zit
use super::server_lock_tests::sample;
use super::ServerLock;

#[test]
fn is_indented_json_ending_in_a_newline_that_decodes_back() {
    let text = sample().encode();
    assert!(text.starts_with("{\n  \"pid\": 42,\n"), "{text}");
    assert!(text.ends_with("}\n"));
    assert_eq!(ServerLock::decode(&text), Some(sample()));
}
