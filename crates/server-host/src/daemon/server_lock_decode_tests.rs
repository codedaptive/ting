// codechi:test zit
use super::server_lock_tests::sample;
use super::ServerLock;
use serde_json::json;

#[test]
fn anything_but_a_complete_record_is_no_record() {
    for raw in [
        "".to_string(),
        "  \n".to_string(),
        "{oops".to_string(),
        json!({"pid": 42}).to_string(),
        json!({"pid": "42", "version": "v", "socketPath": "/s", "startedAt": 1, "stateDir": "/s", "stateId": "1:2"}).to_string(),
        json!({"pid": 42, "version": "v", "socketPath": "/s", "startedAt": 1, "stateDir": "/s", "stateId": ""}).to_string(),
    ] {
        assert_eq!(ServerLock::decode(&raw), None, "{raw}");
    }
}

#[test]
fn a_complete_record_decodes_and_extra_keys_are_ignored() {
    let mut value = serde_json::to_value(sample()).unwrap();
    value["extra"] = json!(true);
    assert_eq!(ServerLock::decode(&value.to_string()), Some(sample()));
}
