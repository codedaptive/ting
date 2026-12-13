//! Compact context markdown, with generated blocks last and generated related symbols excluded.
use crate::TaskContext;
pub fn format_context_as_markdown(context: &TaskContext, is_generated: &dyn Fn(&str) -> bool) -> String {
    let mut lines = vec!["## Code Context\n".into(), format!("**Query:** {}\n", context.query)];
    let mut entries = context.entry_points.iter().collect::<Vec<_>>();
    entries.sort_by_key(|n| is_generated(&n.file_path));
    if !entries.is_empty() {
        lines.push("### Entry Points\n".into());
        for n in entries {
            let at = if n.start_line > 0 { format!(":{}", n.start_line) } else { String::new() };
            lines.push(format!("- **{}** ({}) - {}{at}", n.name, n.kind, n.file_path));
            if let Some(sig) = n.signature.as_ref().filter(|s| !s.is_empty()) {
                lines.push(format!("  `{sig}`"));
            }
        }
        lines.push(String::new());
    }
    let others = context
        .subgraph
        .nodes()
        .iter()
        .filter(|n| !context.entry_points.iter().any(|e| e.id == n.id) && !is_generated(&n.file_path))
        .take(10)
        .collect::<Vec<_>>();
    if !others.is_empty() {
        lines.push("### Related Symbols\n".into());
        let mut files: Vec<(&str, Vec<String>)> = Vec::new();
        for n in others {
            let label = format!("{}:{}", n.name, n.start_line);
            if let Some((_, names)) = files.iter_mut().find(|(p, _)| *p == n.file_path) {
                names.push(label);
            } else {
                files.push((&n.file_path, vec![label]));
            }
        }
        for (path, names) in files {
            lines.push(format!("- {path}: {}", names.join(", ")));
        }
        lines.push(String::new());
    }
    if !context.code_blocks.is_empty() {
        let mut blocks = context.code_blocks.iter().collect::<Vec<_>>();
        blocks.sort_by_key(|b| is_generated(&b.file_path));
        lines.push("### Code\n".into());
        for b in blocks {
            lines.push(format!(
                "#### {} ({}:{})\n",
                b.node.as_ref().map_or("Unknown", |n| n.name.as_str()),
                b.file_path,
                b.start_line
            ));
            lines.push(format!("```{}", b.language));
            lines.push(b.content.clone());
            lines.push("```\n".into());
        }
    }
    lines.join("\n")
}
