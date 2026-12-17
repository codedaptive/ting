// codechi:test zut
use super::ServerHello;
use serde_json::json;

#[test]
fn uses_the_forks_keys() {
    let hello = ServerHello {
        ccting: "0.1.0".into(),
        pid: 9,
        socket_path: "/s.sock".into(),
        protocol: 1,
    };
    let value = serde_json::to_value(&hello).unwrap();
    assert_eq!(
        value,
        json!({"ccting": "0.1.0", "pid": 9, "socketPath": "/s.sock", "protocol": 1})
    );
    assert_eq!(serde_json::from_value::<ServerHello>(value).unwrap(), hello);
}
