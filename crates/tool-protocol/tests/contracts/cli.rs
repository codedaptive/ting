use serde_json::{from_value, json, to_value, Value};
use tool_protocol::{CliCommandAnswer, CliCommandRequest};

pub(super) fn minimal() -> Value {
    json!({"command":"files","args":[],"launchDir":"/repo","start":"/repo/src"})
}

#[test]
fn full_request() {
    let wire = json!({
        "command":"callers","args":["main","--json"],"launchDir":"/repo","start":"/repo/src",
        "startIsRoot":true,"folder":".custom","glyphs":{"unicode":true},"env":{"COLOR":"0"},"stdin":"x"
    });
    let request: CliCommandRequest = from_value(wire.clone()).unwrap();
    assert_eq!(request.folder.as_deref(), Some(".custom"));
    assert!(request.start_is_root);
    assert_eq!(to_value(request).unwrap(), wire);
}

#[test]
fn minimal_request() {
    let mut null = minimal();
    null["folder"] = Value::Null;
    for wire in [minimal(), null] {
        let request: CliCommandRequest = from_value(wire).unwrap();
        assert!(!request.start_is_root);
        assert!(request.glyphs.is_null());
        assert!(request.env.is_empty());
        assert_eq!(request.stdin, None);
        assert_eq!(request.folder, None);
        assert!(to_value(request).unwrap().get("folder").is_none());
    }
}

#[test]
fn required_fields() {
    for field in ["command", "args", "launchDir", "start"] {
        let mut wire = minimal();
        wire.as_object_mut().unwrap().remove(field);
        assert!(from_value::<CliCommandRequest>(wire).is_err(), "{field}");
    }
}

#[test]
fn answer() {
    let answer = CliCommandAnswer::default();
    assert_eq!(
        to_value(answer).unwrap(),
        json!({"stdout":"","stderr":"","exitCode":0})
    );
    let wire = json!({"stdout":"partial\n","stderr":"error\n","exitCode":1});
    let failure: CliCommandAnswer = from_value(wire.clone()).unwrap();
    assert_eq!(failure.exit_code, 1);
    assert_eq!(to_value(failure).unwrap(), wire);
}
