// codechi:test rit
use super::absolute_param::absolute_param;
use ::server_core::protocol::ErrorCode;
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn zut_absolute_param_takes_an_absolute_path_or_names_the_key() {
    let rows: [(Option<Value>, Result<&str, &str>); 6] = [
        (Some(json!({"launchDir": "/a/b"})), Ok("/a/b")),
        (None, Err("Missing launchDir")),
        (Some(json!({})), Err("Missing launchDir")),
        (Some(json!({"launchDir": "  "})), Err("Missing launchDir")),
        (Some(json!({"launchDir": 5})), Err("Missing launchDir")),
        (Some(json!({"launchDir": "rel/x"})), Err("The launchDir must be an absolute path: rel/x")),
    ];
    for (params, expected) in rows {
        let got = absolute_param(params.as_ref(), "launchDir");
        let expected = expected
            .map(Path::new)
            .map_err(|message| (ErrorCode::InvalidParams, message.to_string()));
        assert_eq!(got, expected, "{params:?}");
    }
}
