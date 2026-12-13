//! Compare the fork's graph with native extraction without unstable IDs and timestamps.

use extract_base::tree_sitter::extract_tree_sitter;
use extract_pascal_walker::PascalExtractor;
use std::collections::HashMap;

fn quoted(value: &str) -> String {
    format!("{value:?}")
}
fn optional(value: Option<&str>) -> String {
    value.map(quoted).unwrap_or_else(|| "-".into())
}
fn flag(value: Option<bool>) -> String {
    value.map(|v| v.to_string()).unwrap_or_else(|| "-".into())
}

pub(super) fn compare(source: &str, expected: &str) {
    compare_path("Unit1.pas", source, expected);
}

pub(super) fn compare_path(path: &str, source: &str, expected: &str) {
    let graph = extract_tree_sitter(path, source, &PascalExtractor);
    let names: HashMap<_, _> =
        graph.nodes.iter().map(|n| (n.id.as_str(), format!("{}:{}", n.kind.as_str(), n.qualified_name))).collect();
    let identity = |id: &str| quoted(names.get(id).unwrap_or_else(|| panic!("unmapped node {id}")));
    let mut rows = Vec::new();
    for n in &graph.nodes {
        rows.push(
            vec![
                quoted("node"),
                quoted(n.kind.as_str()),
                quoted(&n.name),
                quoted(&n.qualified_name),
                n.start_line.to_string(),
                n.end_line.to_string(),
                n.start_column.to_string(),
                n.end_column.to_string(),
                optional(n.signature.as_deref()),
                optional(n.visibility.map(|v| v.as_str())),
                flag(n.is_static),
                flag(n.is_exported),
                optional(n.return_type.as_deref()),
            ]
            .join("\t"),
        );
    }
    for e in &graph.edges {
        rows.push(vec![quoted("edge"), identity(&e.source), identity(&e.target), quoted(e.kind.as_str())].join("\t"));
    }
    for r in &graph.unresolved_references {
        let mut fields = vec![
            quoted("ref"),
            identity(&r.from_node_id),
            quoted(&r.reference_name),
            quoted(r.reference_kind.as_str()),
            r.line.to_string(),
            r.column.to_string(),
        ];
        if let Some(candidates) = &r.candidates {
            fields.extend([
                quoted("candidates"),
                format!("[{}]", candidates.iter().map(|s| quoted(s)).collect::<Vec<_>>().join(",")),
            ]);
        }
        if let Some(path) = &r.file_path {
            fields.extend([quoted("filePath"), quoted(path)]);
        }
        if let Some(language) = r.language {
            fields.extend([quoted("language"), quoted(language.as_str())]);
        }
        assert_eq!(r.row_id, None, "an extracted reference cannot have a database row ID");
        rows.push(fields.join("\t"));
    }
    rows.sort();
    assert_eq!(rows, expected.lines().collect::<Vec<_>>());
}
