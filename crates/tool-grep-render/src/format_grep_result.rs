use tool_grep_index::result::{GrepGroup, GrepResult};
use super::format_grep_header;
use shared::PROGRAM_NAME;

/// Port of grep-format.ts `formatGrepResult`, with truncation above the grouped hits.
pub fn format_grep_result(result: &GrepResult) -> String {
    let mut text = format_grep_header(result);
    let mut parts = Vec::new();
    if result.truncated.hits > 0 {
        parts.push(format!(
            "{} beyond the cap",
            plural(result.truncated.hits, "more hit")
        ));
    }
    if result.truncated.files > 0 {
        parts.push(format!(
            "{} unreadable",
            plural(result.truncated.files, "indexed file")
        ));
    }
    if !parts.is_empty() {
        text.push_str(&format!(
            "\n(truncated: {} — narrow with --in or refine the pattern)",
            parts.join(", ")
        ));
    }
    for group in &result.groups {
        text.push_str("\n\n");
        text.push_str(&group_header(group));
        for hit in &group.hits {
            text.push_str(&format!("\n  L{}: {}", hit.line, hit.text));
            if hit.cut_surrogate.is_some() {
                // Node's stdout encodes a lone surrogate as U+FFFD.
                text.push('\u{fffd}');
            }
        }
    }
    text.truncate(text.trim_end_matches('\n').len());
    text.push('\n');
    text
}

fn plural(count: usize, word: &str) -> String {
    format!("{count} {word}{}", if count == 1 { "" } else { "s" })
}

fn group_header(group: &GrepGroup) -> String {
    let edges = match group.questionable_in_degree {
        Some(q) if q > 0 => format!("{} in-edges ({q} questionable)", group.in_degree),
        _ => format!("{} in-edges", group.in_degree),
    };
    if let Some(symbol) = &group.symbol {
        return format!(
            "{} · {} · {}:{} · {edges}",
            symbol.name, symbol.kind, symbol.path, symbol.span
        );
    }
    if group.stale {
        return format!(
            "{} (changed since indexed, not attributed; run {PROGRAM_NAME} sync)",
            group.path
        );
    }
    format!("{} (module level) · {edges}", group.path)
}
