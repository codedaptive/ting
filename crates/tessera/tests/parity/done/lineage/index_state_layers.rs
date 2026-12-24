use serde_json::Value;

use super::split_trailer;

pub fn index_state_layers(raw: &str, levels: usize) -> Result<(), String> {
    match serde_json::from_str::<Value>(split_trailer(raw).0) {
        Ok(answer) if answer.is_object() => json_layers(&answer, levels),
        _ => {
            let n = raw.lines().filter(|line| is_index_line(line)).count();
            if n == levels { Ok(()) } else { Err(format!("{n} Index lines, want {levels}")) }
        }
    }
}

fn json_layers(answer: &Value, levels: usize) -> Result<(), String> {
    let entries = answer["indexState"].as_array().map_or(&[][..], Vec::as_slice);
    if entries.len() != levels {
        return Err(format!("indexState has {} layers, want {levels}", entries.len()));
    }
    let own = |entry: &Value| entry.get("generation").is_some();
    if entries.first().is_some_and(|first| !own(first)) {
        return Err("indexState entry 1 is not the own layer".into());
    }
    match entries.iter().skip(1).position(own) {
        Some(at) => Err(format!("indexState entry {} is an own layer, want only the first", at + 2)),
        None => Ok(()),
    }
}

fn is_index_line(line: &str) -> bool {
    line.strip_prefix("Index: ").and_then(|rest| rest.rsplit_once(" write ")).is_some_and(|(revision, write)| {
        !revision.is_empty() && !write.is_empty() && write.bytes().all(|b| b.is_ascii_digit())
    })
}
