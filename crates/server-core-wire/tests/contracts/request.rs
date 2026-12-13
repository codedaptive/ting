use serde_json::{json, Value};
use server_core_wire::protocol::{error_reply, error_reply_named, result_reply, server_info, ErrorCode};

#[test]
fn errors() {
    for (code, number) in [
        (ErrorCode::ParseError, -32700),
        (ErrorCode::InvalidRequest, -32600),
        (ErrorCode::MethodNotFound, -32601),
        (ErrorCode::InvalidParams, -32602),
        (ErrorCode::InternalError, -32603),
    ] {
        for id in [Value::Null, json!(0), json!("id")] {
            let mut expected = json!({"jsonrpc":"2.0","id":id,"error":{"code":number,"message":"Ω\n"}});
            assert_eq!(error_reply(id.clone(), code, "Ω\n"), expected);
            expected["error"]["data"] = json!({"errorName":"Locked"});
            assert_eq!(error_reply_named(id, code, "Ω\n", "Locked"), expected);
        }
    }
}

#[test]
fn replies() {
    for result in [Value::Null, json!({"text":"a\nb"}), json!([])] {
        assert_eq!(
            result_reply(json!("id"), result.clone()),
            json!({"jsonrpc":"2.0","id":"id","result":result})
        );
    }
}

#[test]
fn identity() {
    assert_eq!(server_info(), json!({"name":"ccting","version":env!("CARGO_PKG_VERSION")}));
}
