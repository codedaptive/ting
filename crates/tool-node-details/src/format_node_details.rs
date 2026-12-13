//! `format_node_details`: the head of one symbol's `node` section.

use ::shared::Node;
use ::tool_support::handlers::symbols::line_suffix;
use ::search::search::js_length;

use ::tool_support::text::number_source_lines;

/// The fork's `formatNodeDetails`: `**<name>** (<kind>)`, a blank line, `**Location:** <path>:<line>`, the
/// signature when there is one, the docstring when it is under 200 UTF-16 units; then the container's `outline`
/// with the fork's pointer to its members, or else the `code` in a fence named for the language, numbered from the
/// node's start line (unnumbered for line 0). An empty `code` prints no fence, as the fork's falsy test does.
pub fn format_node_details(node: &Node, code: Option<&str>, outline: Option<&str>) -> String {
    let mut lines = vec![
        format!("**{}** ({})", node.name, node.kind),
        String::new(),
        format!(
            "**Location:** {}{}",
            node.file_path,
            line_suffix(node.start_line)
        ),
    ];
    if let Some(signature) = node.signature.as_deref().filter(|s| !s.is_empty()) {
        lines.push(format!("**Signature:** `{signature}`"));
    }
    if let Some(doc) = node
        .docstring
        .as_deref()
        .filter(|d| !d.is_empty() && js_length(d) < 200)
    {
        lines.push(String::new());
        lines.push(doc.to_string());
    }
    if let Some(outline) = outline.filter(|o| !o.is_empty()) {
        lines.push(String::new());
        lines.push(outline.to_string());
        lines.push(String::new());
        lines.push(format!(
            "> Structural outline only. Read `{}` or call node on a specific member for its body.",
            node.file_path
        ));
    } else if let Some(code) = code.filter(|c| !c.is_empty()) {
        let numbered = if node.start_line == 0 {
            code.to_string()
        } else {
            number_source_lines(code, node.start_line)
        };
        lines.push(String::new());
        lines.push(format!("```{}", node.language));
        lines.push(numbered);
        lines.push("```".to_string());
    }
    lines.join("\n")
}
