// codechi:test zut
use super::RegisteredProject;
use serde_json::json;

#[test]
fn serialization_writes_null_common_dir_and_omits_absent_nonce() {
    let project = RegisteredProject {
        root: "/x/r".into(),
        common_dir: None,
        flags: 0,
        registered_at: "2026-11-12T10:20:30.000Z".into(),
        seed_nonce: None,
    };
    assert_eq!(
        serde_json::to_value(project).unwrap(),
        json!({
            "root": "/x/r",
            "commonDir": null,
            "flags": 0,
            "registeredAt": "2026-11-12T10:20:30.000Z"
        })
    );
}

#[test]
fn serialization_writes_present_nonce_and_common_dir_with_fork_names() {
    let project = RegisteredProject {
        root: "/x/r".into(),
        common_dir: Some("/x/common".into()),
        flags: 2,
        registered_at: "2026-11-12T10:20:30.000Z".into(),
        seed_nonce: Some("seed-1".into()),
    };
    assert_eq!(
        serde_json::to_value(project).unwrap(),
        json!({
            "root": "/x/r",
            "commonDir": "/x/common",
            "flags": 2,
            "registeredAt": "2026-11-12T10:20:30.000Z",
            "seedNonce": "seed-1"
        })
    );
}

#[test]
fn deserialization_accepts_fork_written_record() {
    let project: RegisteredProject = serde_json::from_str(
        r#"{"root":"/x/r","commonDir":"/x/common","flags":2,"registeredAt":"2026-11-12T10:20:30.000Z","seedNonce":"seed-1"}"#,
    ).unwrap();
    assert_eq!(
        project,
        RegisteredProject {
            root: "/x/r".into(),
            common_dir: Some("/x/common".into()),
            flags: 2,
            registered_at: "2026-11-12T10:20:30.000Z".into(),
            seed_nonce: Some("seed-1".into()),
        }
    );
}

#[test]
fn deserialization_accepts_null_common_dir_and_omitted_nonce() {
    let project: RegisteredProject = serde_json::from_str(
        r#"{"root":"/x/r","commonDir":null,"flags":0,"registeredAt":"2026-11-12T10:20:30.000Z"}"#,
    ).unwrap();
    assert_eq!(
        project,
        RegisteredProject {
            root: "/x/r".into(),
            common_dir: None,
            flags: 0,
            registered_at: "2026-11-12T10:20:30.000Z".into(),
            seed_nonce: None,
        }
    );
}
