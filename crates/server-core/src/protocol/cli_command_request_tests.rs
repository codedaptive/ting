// codechi:test rit
use super::CliCommandRequest;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[test]
fn zut_cli_command_request_wire_shape() {
    let full = json!({"command": "callers", "args": ["main", "--json"], "launchDir": "/l", "start": "/l/s",
                      "startIsRoot": true, "glyphs": {"unicode": true}, "env": {"NO_COLOR": "1"}, "stdin": "x"});
    let request = CliCommandRequest {
        command: "callers".into(),
        args: vec!["main".into(), "--json".into()],
        launch_dir: PathBuf::from("/l"),
        start: PathBuf::from("/l/s"),
        start_is_root: true,
        folder: None,
        glyphs: json!({"unicode": true}),
        env: BTreeMap::from([("NO_COLOR".to_string(), "1".to_string())]),
        stdin: Some("x".into()),
    };
    assert_eq!(serde_json::to_value(&request).unwrap(), full);
    assert_eq!(serde_json::from_value::<CliCommandRequest>(full).unwrap(), request);

    let bare = json!({"command": "files", "args": [], "launchDir": "/l", "start": "/l"});
    let defaulted = serde_json::from_value::<CliCommandRequest>(bare).unwrap();
    assert_eq!(
        (defaulted.start_is_root, defaulted.glyphs, defaulted.env.len(), defaulted.stdin),
        (false, json!(null), 0, None)
    );
    assert!(serde_json::from_value::<CliCommandRequest>(json!({"command": "files"})).is_err());
}

#[test]
fn zut_cli_command_request_folder_wire_form() {
    let base = || json!({"command": "files", "args": [], "launchDir": "/l", "start": "/l"});
    let with = |folder: Value| {
        let mut params = base();
        params["folder"] = folder;
        params
    };
    // (case, params read, folder read)
    let reads = [
        ("absent", base(), None),
        ("null", with(Value::Null), None),
        ("named", with(json!(".custom")), Some(".custom")),
    ];
    for (case, params, folder) in reads {
        let request = serde_json::from_value::<CliCommandRequest>(params).unwrap();
        assert_eq!(request.folder.as_deref(), folder, "{case}");
    }
    // (case, folder written, the wire's `folder` key)
    let writes = [("None", None, None), ("Some", Some(".custom"), Some(json!(".custom")))];
    for (case, folder, key) in writes {
        let mut request = serde_json::from_value::<CliCommandRequest>(base()).unwrap();
        request.folder = folder.map(String::from);
        assert_eq!(serde_json::to_value(&request).unwrap().get("folder").cloned(), key, "{case}");
    }
}
