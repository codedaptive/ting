use serde_json::Value;

const STATUS_KEYS: [&str; 4] = ["indexPath", "lastIndexed", "dbSizeBytes", "walSizeBytes"];

pub fn strip_index_state(answer: &str, is_status: bool) -> String {
    let lines: Vec<&str> = answer.split_inclusive('\n').collect();
    let trailer = lines
        .iter()
        .position(|line| line.trim_end_matches('\n') == "--- stderr ---")
        .or_else(|| lines.iter().rposition(|line| is_exit(line)))
        .unwrap_or(lines.len());
    let stdout = lines[..trailer].concat();
    let stdout = match serde_json::from_str::<Value>(&stdout) {
        Ok(Value::Object(mut object)) => {
            object.retain(|key, _| {
                key != "indexState" && !(is_status && STATUS_KEYS.contains(&key.as_str()))
            });
            format!("{:#}\n", Value::Object(object))
        }
        _ => without_footer(&lines[..trailer]),
    };
    stdout + &without_footer(&lines[trailer..])
}

fn without_footer(lines: &[&str]) -> String {
    lines.iter().copied().filter(|line| !is_footer(line)).collect()
}

fn is_footer(line: &str) -> bool {
    line.trim_end_matches('\n')
        .strip_prefix("Index: ")
        .and_then(|rest| rest.rsplit_once(" write "))
        .is_some_and(|(revision, count)| {
            !revision.is_empty() && !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit())
        })
}

fn is_exit(line: &str) -> bool {
    let line = line.trim_end_matches('\n');
    line.starts_with("--- exit ") && line.ends_with(" ---")
}
