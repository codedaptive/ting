use super::{storage_totals, StorageStep};

pub fn storage_record(step: &StorageStep) -> String {
    let [graph, generation, search, other] = storage_totals(step);
    let peak = step.peak.map_or_else(|| "unknown".into(), |bytes| format!("{bytes} B"));
    let mut text = format!(
        "graph {graph} B, generation {generation} B, search {search} B, other {other} B, peak {peak}"
    );
    let absent: Vec<_> = step.files.iter()
        .filter(|file| file.bytes.is_none())
        .map(|file| format!("{}/{}", file.area, file.name))
        .collect();
    if !absent.is_empty() {
        text.push_str(&format!("; absent {}", absent.join(", ")));
    }
    if !step.unread.is_empty() {
        text.push_str(&format!("; status unknown for {}", step.unread.join(", ")));
    }
    text.push_str("; pins ");
    if step.pins.is_empty() {
        text.push_str(if step.unread.is_empty() { "none" } else { "unknown" });
    } else {
        let pins: Vec<_> = step.pins.iter()
            .map(|(id, folders)| format!("{id}: {}", folders.join(", ")))
            .collect();
        text.push_str(&pins.join("; "));
    }
    text
}
