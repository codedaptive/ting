use serde_json::Value;

const STATUS_KEYS: [&str; 4] = ["indexPath", "lastIndexed", "dbSizeBytes", "walSizeBytes"];

pub fn strip_index_state(answer: &str, other: &str, is_status: bool) -> String {
    let (stdout, trailer) = split_answer(answer);
    let stdout = match serde_json::from_str::<Value>(&stdout.concat()) {
        Ok(Value::Object(mut object)) => {
            let peer = serde_json::from_str::<Value>(&split_answer(other).0.concat()).unwrap_or_default();
            let unread: std::collections::BTreeSet<String> = [object.get("notReadInTime"), peer.get("notReadInTime")]
                .into_iter()
                .flatten()
                .filter_map(Value::as_array)
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            let marked = !unread.is_empty();
            object.retain(|key, _| {
                key != "indexState"
                    && key != "layerBuild"
                    && !(is_status && STATUS_KEYS.contains(&key.as_str()))
                    && !(marked && (key == "notReadInTime" || unread.contains(key)))
            });
            if marked {
                if let Some(Value::Object(index)) = object.get_mut("index") {
                    index.retain(|key, _| !unread.contains(key));
                }
            }
            format!("{:#}\n", Value::Object(object))
        }
        _ => without_footer(&stdout),
    };
    stdout + &without_footer(&trailer)
}

fn split_answer(answer: &str) -> (Vec<&str>, Vec<&str>) {
    let mut lines: Vec<&str> = answer.split_inclusive('\n').collect();
    let trailer = lines
        .iter()
        .position(|line| line.trim_end_matches('\n') == "--- stderr ---")
        .or_else(|| lines.iter().rposition(|line| is_exit(line)))
        .unwrap_or(lines.len());
    let trailer = lines.split_off(trailer);
    (lines, trailer)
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
