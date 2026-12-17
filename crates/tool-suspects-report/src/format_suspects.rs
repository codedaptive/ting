//! `format_suspects`: the text report (fork `formatSuspects`).

use super::Suspect;
use shared_text::js_number_string;

/// A header line, one rank line per target and its listed edges indented, joined by `\n` with no trailing newline.
/// An empty flag list prints as an empty field; a missing line prints `?`, a missing reference name `-`, and the
/// confidence as JavaScript's `String(number)` does (`1`, `0.7`).
pub fn format_suspects(suspects: &[Suspect]) -> String {
    if suspects.is_empty() {
        return "No suspect call edges.".to_string();
    }
    let total: usize = suspects.iter().map(|s| s.edge_count).sum();
    let mut lines = vec![format!("{} suspect targets ({total} call edges)", suspects.len())];
    for (i, s) in suspects.iter().enumerate() {
        let flags: Vec<&str> = s.flags.iter().map(|flag| flag.as_str()).collect();
        lines.push(format!(
            "{}. [score {}] {}  {}:{}  {} call(s)  {}  defs={}",
            i + 1,
            s.score,
            s.target_qualified_name,
            s.target_file,
            s.target_line,
            s.edge_count,
            flags.join(", "),
            s.definitions
        ));
        for e in &s.edges {
            lines.push(format!(
                "    {}  {}:{}  {}  {} {}",
                e.caller_name,
                e.caller_file,
                e.line.map_or("?".to_string(), |line| line.to_string()),
                e.ref_name.as_deref().unwrap_or("-"),
                e.resolved_by,
                js_number_string(e.confidence)
            ));
        }
    }
    lines.join("\n")
}
