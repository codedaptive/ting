//! Admit weak lexical retrieval without claiming that its context is comprehensive.
use crate::LOW_CONFIDENCE_MARKER;
use shared_model::Node;
pub fn build_low_confidence_note(entries: &[Node]) -> String {
    let mut dirs = Vec::new();
    for n in entries {
        let dir =
            n.file_path.rsplit_once('/').filter(|(d, _)| !d.is_empty()).map_or(n.file_path.as_str(), |(d, _)| d);
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
        if dirs.len() >= 4 {
            break;
        }
    }
    let dir_line = if dirs.is_empty() {
        String::new()
    } else {
        format!(
            "\n- `files` a likely area: {}",
            dirs.iter().map(|d| format!("`{d}`")).collect::<Vec<_>>().join(", ")
        )
    };
    format!("\n\n{LOW_CONFIDENCE_MARKER}\n\nThis query matched mostly on common words, so the entry points above may be off-target — treat them as a starting point, not a complete answer. For a reliable result:\n- `explore` with the **exact symbol names** you are after (class / function / method names), or\n- `search <name>` for one specific symbol{dir_line}\n\nDo not assume the list above is comprehensive.")
}
