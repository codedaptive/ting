// codechi:test zut
use super::RegisteredProject;
use serde_json::json;

#[test]
fn serialization_writes_null_common_dir() {
    let project = RegisteredProject {
        root: "/x/r".into(),
        common_dir: None,
        flags: 0,
        registered_at: "2026-11-12T10:20:30.000Z".into(),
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
fn serialization_writes_common_dir_with_fork_names() {
    let project = RegisteredProject {
        root: "/x/r".into(),
        common_dir: Some("/x/common".into()),
        flags: 2,
        registered_at: "2026-11-12T10:20:30.000Z".into(),
    };
    assert_eq!(
        serde_json::to_value(project).unwrap(),
        json!({
            "root": "/x/r",
            "commonDir": "/x/common",
            "flags": 2,
            "registeredAt": "2026-11-12T10:20:30.000Z"
        })
    );
}

#[test]
fn deserialization_accepts_fork_written_record() {
    let project: RegisteredProject = serde_json::from_str(
        r#"{"root":"/x/r","commonDir":"/x/common","flags":2,"registeredAt":"2026-11-12T10:20:30.000Z"}"#,
    ).unwrap();
    assert_eq!(
        project,
        RegisteredProject {
            root: "/x/r".into(),
            common_dir: Some("/x/common".into()),
            flags: 2,
            registered_at: "2026-11-12T10:20:30.000Z".into(),
        }
    );
}

#[test]
fn deserialization_accepts_null_common_dir() {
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
        }
    );
}
