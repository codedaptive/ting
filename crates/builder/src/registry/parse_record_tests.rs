// codechi:test zit
use super::{parse_record, RegisteredProject};
use serde_json::{json, Value};

fn valid_record() -> Value {
    json!({
        "root": "/x/r",
        "commonDir": "/x/common",
        "flags": 3,
        "registeredAt": "2026-11-12T10:20:30.000Z",
        "seedNonce": "nonce"
    })
}

#[test]
fn accepts_fork_record_for_canonical_root() {
    assert_eq!(
        parse_record(
            r#"{"root":"/x/r","commonDir":"/x/common","flags":3,"registeredAt":"2026-11-12T10:20:30.000Z","seedNonce":"nonce"}"#,
            "/x/r"
        ),
        Some(RegisteredProject {
            root: "/x/r".into(),
            common_dir: Some("/x/common".into()),
            flags: 3,
            registered_at: "2026-11-12T10:20:30.000Z".into(),
            seed_nonce: Some("nonce".into()),
        })
    );
}

#[test]
fn accepts_null_common_dir_and_absent_nonce() {
    assert_eq!(
        parse_record(
            r#"{"root":"/x/r","commonDir":null,"flags":0,"registeredAt":"2026-11-12T10:20:30.000Z"}"#,
            "/x/r"
        ),
        Some(RegisteredProject {
            root: "/x/r".into(),
            common_dir: None,
            flags: 0,
            registered_at: "2026-11-12T10:20:30.000Z".into(),
            seed_nonce: None,
        })
    );
}

#[test]
fn rejects_unparseable_json() {
    assert_eq!(parse_record("{broken", "/x/r"), None);
}

#[test]
fn rejects_missing_required_fields() {
    for key in ["root", "flags", "registeredAt", "commonDir"] {
        let mut record = valid_record();
        record.as_object_mut().unwrap().remove(key);
        assert_eq!(parse_record(&record.to_string(), "/x/r"), None, "missing {key}");
    }
}

#[test]
fn rejects_wrong_typed_required_fields() {
    for (key, value) in [
        ("root", json!(123)),
        ("flags", json!("3")),
        ("registeredAt", json!(false)),
        ("commonDir", json!(123)),
    ] {
        let mut record = valid_record();
        record[key] = value;
        assert_eq!(parse_record(&record.to_string(), "/x/r"), None, "wrong type for {key}");
    }
}

#[test]
fn rejects_present_non_string_nonce_including_null() {
    for value in [json!(null), json!(123), json!(false), json!({})] {
        let mut record = valid_record();
        record["seedNonce"] = value;
        assert_eq!(parse_record(&record.to_string(), "/x/r"), None);
    }
}

#[test]
fn rejects_record_for_different_root() {
    assert_eq!(parse_record(&valid_record().to_string(), "/other/root"), None);
}
