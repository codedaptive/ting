use serde_json::Value;

pub fn null_paths(ting: &Value, reference: &Value) -> Vec<Vec<String>> {
    let mut paths = Vec::new();
    walk(ting, reference, &mut Vec::new(), &mut paths);
    paths
}

fn walk(ting: &Value, reference: &Value, path: &mut Vec<String>, paths: &mut Vec<Vec<String>>) {
    if reference.is_null() && !ting.is_null() {
        paths.push(path.clone());
        return;
    }
    let mut descend = |segment: String, actual: &Value, expected: &Value| {
        path.push(segment);
        walk(actual, expected, path, paths);
        path.pop();
    };
    match (ting, reference) {
        (Value::Object(actual), Value::Object(fields)) => {
            for (key, value) in fields {
                if let Some(peer) = actual.get(key) {
                    descend(key.clone(), peer, value);
                }
            }
        }
        (Value::Array(actual), Value::Array(items)) => {
            for (i, (peer, value)) in actual.iter().zip(items).enumerate() {
                descend(i.to_string(), peer, value);
            }
        }
        _ => {}
    }
}
