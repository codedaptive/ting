//! The facts a language run needs from an MCP status answer (status/text).

/// The node count and the indexed languages of a status answer in MCP text form, or `None` when it has no
/// `**Total nodes:** N` line. The languages are the names of the `- <name>: ...` bullets under the
/// `**Languages:**` heading, in answer order; the fork writes `- rust: 869 (862 with symbols)`, Tessera
/// `- rust: 869`. The list ends at a blank line, the next `**` heading or the `--- exit` line, so bullets under
/// other headings (`**Nodes by Kind:**`) are never read as languages.
pub fn status_text_facts(text: &str) -> Option<(u64, Vec<String>)> {
    let nodes = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("**Total nodes:**"))?
        .trim()
        .parse()
        .ok()?;
    let languages = text
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "**Languages:**")
        .skip(1)
        .take_while(|line| !line.is_empty() && !line.starts_with("**") && !line.starts_with("--- exit"))
        .filter_map(|line| line.strip_prefix("- ")?.split_once(':'))
        .map(|(name, _)| name.trim().to_string())
        .collect();
    Some((nodes, languages))
}
