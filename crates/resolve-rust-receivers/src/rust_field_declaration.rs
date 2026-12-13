//! `rust_field_declaration`: pin-project fields remain readable even when their macro hides the struct node.

use resolve_rust_context::rust_lines_of;
use resolve_rust_types::rust_name_captures;
use resolve_rust_type_lookup::rust_type_text_at;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::NodeKind;

/// A field's written type and whether its own declaration has `#[pin]` (fork `rustFieldDeclaration`).
pub(crate) fn rust_field_declaration(
    owner: &str,
    field: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<(String, bool)> {
    let mut owners: Vec<_> = cx
        .ctx
        .get_nodes_by_name(owner)
        .into_iter()
        .filter(|n| {
            n.language == Language::Rust && matches!(n.kind, NodeKind::Struct | NodeKind::Union)
        })
        .collect();
    owners.sort_by_key(|n| n.file_path != r.file_path);
    let mut spans = Vec::new();
    for n in owners {
        if let Some(lines) = rust_lines_of(&n.file_path, cx) {
            spans.push(
                lines
                    .iter()
                    .skip(usize::try_from(n.start_line.saturating_sub(1)).ok()?)
                    .take(usize::try_from(n.end_line.saturating_sub(n.start_line) + 1).ok()?)
                    .cloned()
                    .collect::<Vec<_>>(),
            );
        }
    }
    if spans.is_empty() {
        let lines = rust_lines_of(&r.file_path, cx)?;
        let start = lines.iter().position(|l| {
            rust_name_captures(owner, l.split("//").next().unwrap_or_default(), |owner| {
                format!(r"\bstruct\s+{owner}\b")
            })
            .is_some()
        })?;
        let mut depth = 0;
        let mut opened = false;
        let end = lines
            .iter()
            .enumerate()
            .skip(start)
            .find_map(|(i, line)| {
                for c in line.split("//").next().unwrap_or_default().bytes() {
                    match c {
                        b'{' => {
                            depth += 1;
                            opened = true;
                        }
                        b'}' => depth -= 1,
                        _ => {}
                    }
                }
                (opened && depth <= 0).then_some(i + 1)
            })
            .unwrap_or(lines.len());
        spans.push(lines[start..end].to_vec());
    }
    for span in spans {
        for (i, line) in span.iter().enumerate() {
            let line = line.split("//").next().unwrap_or_default();
            if let Some(m) = rust_name_captures(field, line, |field| {
                format!(r"(?:^|[\s{{(,])(?:pub(?:\([^)]*\))?\s+)?{field}\s*:\s*(.*)$")
            }) {
                let pinned = line.contains("#[pin]")
                    || i.checked_sub(1)
                        .and_then(|i| span.get(i))
                        .is_some_and(|s| s.trim() == "#[pin]");
                return Some((rust_type_text_at(&m[1]).to_string(), pinned));
            }
        }
    }
    None
}
