use crate::daemon::{ServerHello, TING};
use serde_json::json;

#[test]
fn zut_server_hello_preserves_ting_identity_and_release_protocol() {
    for (line, socket, protocol) in [
        (r#"{"ccting":"1.2.0","pid":42,"socketPath":"/s","protocol":1}"#, "/s", 1),
        (r#"{"ccting":"1.2.0","pid":42}"#, "", 0),
    ] {
        let hello = ccsrv_daemon::ServerHello::parse(line, &TING).unwrap();
        assert_eq!(
            json!(ServerHello::from(hello)),
            json!({"ccting": "1.2.0", "pid": 42, "socketPath": socket, "protocol": protocol}),
            "{line}"
        );
    }
}
