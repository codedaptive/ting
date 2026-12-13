//! Parse source with the existing grammar registry and walk only the call site's enclosing function story.
use crate::{branch_early_guards, branch_enclosing_guards, branch_rules_for, BranchGuard, BranchRules};
use tree_sitter::{Node, Parser, Point};
pub fn branch_guards_in_source(
    source: &str,
    language: &str,
    line: u32,
    column: Option<u32>,
) -> Result<Vec<BranchGuard>, String> {
    let Some(rules) = branch_rules_for(language) else {
        return Ok(Vec::new());
    };
    let Some(grammar) = ::kernel::langs::grammar_for(language) else {
        return Ok(Vec::new());
    };
    // The fork bounds query-time parsing at 256 KiB; huge files simply have no branch annotation.
    if source.len() > 256 * 1024 {
        return Ok(Vec::new());
    }
    let mut parser = Parser::new();
    parser.set_language(&grammar).map_err(|e| format!("branch grammar: {e}"))?;
    let tree = parser.parse(source, None).ok_or_else(|| "branch source parse did not complete".to_string())?;
    let Some(node) = site_node(tree.root_node(), source, line, column)? else {
        return Ok(Vec::new());
    };
    Ok(walk(node, source, language, &rules))
}
fn site_node<'a>(
    root: Node<'a>,
    source: &str,
    line: u32,
    column: Option<u32>,
) -> Result<Option<Node<'a>>, String> {
    let Some(row) = line.checked_sub(1).and_then(|r| usize::try_from(r).ok()) else {
        return Ok(None);
    };
    let Some(text) = source.split('\n').nth(row) else {
        return Ok(None);
    };
    let col = match column {
        Some(c) => usize::try_from(c).map_err(|e| e.to_string())?,
        None => text.char_indices().find(|(_, c)| !::search::search::is_js_whitespace(*c)).map_or(0, |(i, _)| i),
    };
    let point = Point { row, column: col };
    let Some(mut node) = root.descendant_for_point_range(point, point) else {
        return Ok(None);
    };
    loop {
        let mut cursor = node.walk();
        let next =
            node.named_children(&mut cursor).find(|n| n.start_position() <= point && point < n.end_position());
        let Some(next) = next else {
            break;
        };
        node = next;
    }
    Ok(Some(node))
}
fn walk(mut node: Node<'_>, source: &str, language: &str, rules: &BranchRules) -> Vec<BranchGuard> {
    let mut found = Vec::new();
    while let Some(parent) = node.parent() {
        if rules.boundaries.contains(&parent.kind()) {
            break;
        }
        if rules.inline.contains(&parent.kind()) {
            if parent.parent().is_some_and(|n| rules.bindings.contains(&n.kind())) {
                break;
            }
            node = parent;
            continue;
        }
        found.extend(branch_enclosing_guards(parent, node, source, language));
        if rules.blocks.contains(&parent.kind()) {
            found.extend(branch_early_guards(parent, node, source, language));
        }
        node = parent;
    }
    found.retain(|g| !g.text.is_empty());
    found.reverse();
    found
}
