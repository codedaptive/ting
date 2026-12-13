//! The preceding-comment docstring with independent comment filters, from f2b04c92 tree-sitter-helpers.ts:170-260.
//! The kernel's scans slice the source with the tree's own offsets, which are UTF-16 on a walker tree, so
//! the walker reads comment positions through the layer here instead.

use ::tree_sitter::Node;
use extract_base_context::WalkerOptions;
use extract_base_positions::WalkSource;

pub fn filtered_docstring(mut anchor: Node, source: &WalkSource<'_>, options: &WalkerOptions) -> Option<String> {
    while let Some(parent) = anchor.parent().filter(|p| {
        matches!(
            p.kind(),
            "export_statement"
                | "decorated_definition"
                | "lexical_declaration"
                | "variable_declaration"
                | "variable_declarator"
                | "ambient_declaration"
                | "implementation_definition"
        )
    }) {
        anchor = parent;
    }
    let mut comments = Vec::new();
    let mut sibling = anchor.prev_named_sibling();
    while let Some(node) = sibling {
        if matches!(
            node.kind(),
            "comment" | "line_comment" | "block_comment" | "documentation_comment"
        ) {
            comments.push(node);
        } else if !options.docstring_step_over.contains(&node.kind()) {
            break;
        }
        sibling = node.prev_named_sibling();
    }
    comments.reverse();
    let mut first = 0;
    if options.docstring_skips_trailing_comments {
        let mut end_row = 0;
        for comment in &comments {
            let trails = if first == 0 {
                let before = source.text[..source.start_byte(*comment)].trim_end_matches([' ', '\t']);
                !before.is_empty() && !before.ends_with(['\n', '\r'])
            } else {
                source.start_position(*comment).row == end_row
            };
            if !trails {
                break;
            }
            end_row = source.end_position(*comment).row;
            first += 1;
        }
    }
    if options.docstring_skips_detached_comments {
        let mut start = comments.len();
        if start > first && source.end_position(comments[start - 1]).row + 1 == source.start_position(anchor).row {
            start -= 1;
            while start > first && source.end_position(comments[start - 1]).row + 1 >= source.start_position(comments[start]).row
            {
                start -= 1;
            }
        }
        first = start;
    }
    let prose: Vec<_> = comments[first..]
        .iter()
        .filter(|c| !options.docstring_skips_directives || !directive(source.node_text(**c)))
        .map(|c| ::kernel::docstring::clean_comment_markers(source.node_text(*c)))
        .collect();
    (!prose.is_empty()).then(|| prose.join("\n").trim().to_string())
}

fn directive(comment: &str) -> bool {
    let Some(text) = comment.strip_prefix("//") else {
        return false;
    };
    if ["line ", "extern ", "export "].iter().any(|prefix| text.starts_with(prefix)) {
        return true;
    }
    let word = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    let length = text.as_bytes().iter().take_while(|b| word(b)).count();
    length > 0 && text.as_bytes().get(length) == Some(&b':') && text.as_bytes().get(length + 1).is_some_and(word)
}
