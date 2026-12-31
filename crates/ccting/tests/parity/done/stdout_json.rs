use serde_json::Value;

pub fn stdout_json(stdout: &[String]) -> Option<Value> {
    serde_json::from_str::<Value>(&stdout.join("\n")).ok().filter(Value::is_object)
}
