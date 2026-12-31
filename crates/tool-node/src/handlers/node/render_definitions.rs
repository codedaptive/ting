use ::shared::Node;
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;
use ::search::search::js_length;

use super::render_node_section::render_node_section;

const BODY_BUDGET: usize = 12_000;
const HARD_CAP: usize = 16;
const LIST_CAP: usize = 20;

pub fn render_definitions<'a>(
    project: &IndexedProject,
    top: &SparseTop,
    symbol: &str,
    matches: &'a [Node],
    include_code: bool,
) -> (String, Vec<&'a Node>) {
    let header = format!("**{} definitions named \"{symbol}\"**", matches.len());
    let place = |n: &Node| {
        format!(
            "- `{}` ({}) — {}:{}",
            n.name, n.kind, n.file_path, n.start_line
        )
    };
    if !include_code {
        let mut out = vec![
            header,
            String::new(),
            "Re-query with `includeCode: true` to get every body in one call — no need to pick one first.".into(),
            String::new(),
        ];
        out.extend(matches.iter().map(place));
        return (out.join("\n"), matches.iter().collect());
    }
    let mut rendered: Vec<String> = Vec::new();
    let mut listed: Vec<&'a Node> = Vec::new();
    let mut used = 0;
    for node in matches {
        if rendered.len() >= HARD_CAP {
            listed.push(node);
            continue;
        }
        let section = render_node_section(project, top, node, true);
        let length = js_length(&section);
        if rendered.is_empty() || used + length <= BODY_BUDGET {
            rendered.push(section);
            used += length;
        } else {
            listed.push(node);
        }
    }
    let more = if listed.is_empty() {
        String::new()
    } else {
        format!("; {} more listed below", listed.len())
    };
    let mut out = vec![
        header,
        format!(
            "Returning {} in full{more} — pick the one you need (no Read required).",
            rendered.len()
        ),
        String::new(),
        rendered.join("\n\n---\n\n"),
    ];
    if let Some(first) = listed.first() {
        out.extend([String::new(), "**Other definitions**".to_string()]);
        out.extend(listed.iter().take(LIST_CAP).map(|n| place(n)));
        if listed.len() > LIST_CAP {
            out.push(format!("- … +{} more", listed.len() - LIST_CAP));
        }
        let basename = first.file_path.rsplit('/').next().unwrap_or("");
        out.extend([
            String::new(),
            format!("> Need one of these in full? Call node again with `file` (e.g. `\"{basename}\"`) or `line` — do NOT Read it."),
        ]);
    }
    let folded = listed.get(LIST_CAP..).unwrap_or_default();
    let shown = matches.iter().filter(|n| !folded.iter().any(|f| std::ptr::eq(*f, *n))).collect();
    (out.join("\n"), shown)
}
