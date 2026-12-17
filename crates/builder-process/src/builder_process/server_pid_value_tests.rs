// codechi:test zut
use serde_json::{json, Value};

use super::server_pid_value::server_pid_value;

#[test]
fn a_pid_is_a_number_and_none_is_null() {
    let rows = [(Some(4242), json!(4242)), (Some(1), json!(1)), (None, Value::Null)];
    for (pid, expected) in rows {
        assert_eq!(server_pid_value(pid), expected, "{pid:?}");
    }
}
