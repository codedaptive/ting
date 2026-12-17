// codechi:test rit
//! Tests of `registered_project_of`: unit cases.

use super::{record_path, register_project, registered_project_of, RegisterOptions};
use repo_state::git::temp_dir;
use std::path::Path;

fn write_record(state: &Path, root: &Path, body: &str) {
    let path = record_path(state, root.to_str().unwrap());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

#[test]
fn s124_missing_record_returns_none() {
    let state = temp_dir("registry-missing-state");
    let root = temp_dir("registry-missing-root");
    assert_eq!(registered_project_of(&state, &root), None);
}

#[test]
fn s124_unparseable_json_returns_none() {
    let state = temp_dir("registry-bad-json-state");
    let root = temp_dir("registry-bad-json-root");
    write_record(&state, &root, "{not json");
    assert_eq!(registered_project_of(&state, &root), None);
}

#[test]
fn s124_wrong_shape_returns_none() {
    let state = temp_dir("registry-bad-shape-state");
    let root = temp_dir("registry-bad-shape-root");
    let body = serde_json::json!({
        "root": root.to_str().unwrap(),
        "commonDir": null,
        "flags": "two",
        "registeredAt": "2026-11-13T00:00:00.000Z"
    });
    write_record(&state, &root, &body.to_string());
    assert_eq!(registered_project_of(&state, &root), None);
}

#[test]
fn s124_record_for_another_root_returns_none() {
    let state = temp_dir("registry-wrong-root-state");
    let root = temp_dir("registry-wrong-root-root");
    let body = serde_json::json!({
        "root": "/another/root",
        "commonDir": null,
        "flags": 2,
        "registeredAt": "2026-11-13T00:00:00.000Z",
        "seedNonce": "nonce"
    });
    write_record(&state, &root, &body.to_string());
    assert_eq!(registered_project_of(&state, &root), None);
}

#[test]
fn s124_registered_record_is_returned() {
    let state = temp_dir("registry-read-state");
    let root = temp_dir("registry-read-root");
    let registered = register_project(&state, &root, &RegisterOptions {
        seeded: true,
        common_dir: Some("/common".into()),
        seed_nonce: Some("nonce".into()),
        ..RegisterOptions::default()
    }).unwrap();
    assert_eq!(registered_project_of(&state, &root), Some(registered));
}
