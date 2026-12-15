//! `node --file <path> --symbols-only --json`: a file's symbols as one compact JSON object.

use ::shared_model::Node;
use ::shared_model::NodeKind;
use serde::Serialize;
use std::io::{self, Write};

#[derive(Serialize)]
struct FileSymbols<'a> {
    path: &'a str,
    indexed: bool,
    symbols: Vec<SymbolView<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SymbolView<'a> {
    name: &'a str,
    kind: &'static str,
    qualified_name: &'a str,
    start_line: u32,
    end_line: u32,
}

/// Writes `{"path","indexed","symbols":[{"name","kind","qualifiedName","startLine","endLine"}]}` and a newline.
/// `None` means the file is not indexed: `indexed` is false and `symbols` empty. Every node is a row, in the order
/// given, except file, import and export nodes (the same nodes the node tool's symbol map leaves out); there is no
/// row cap.
pub(crate) fn node_symbols_json(
    path: &str,
    nodes: Option<&[Node]>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let symbols = nodes
        .unwrap_or_default()
        .iter()
        .filter(|node| {
            !matches!(
                node.kind,
                NodeKind::File | NodeKind::Import | NodeKind::Export
            )
        })
        .map(|node| SymbolView {
            name: &node.name,
            kind: node.kind.as_str(),
            qualified_name: &node.qualified_name,
            start_line: node.start_line,
            end_line: node.end_line,
        })
        .collect();
    let object = FileSymbols {
        path,
        indexed: nodes.is_some(),
        symbols,
    };
    serde_json::to_writer(&mut *out, &object).map_err(io::Error::other)?;
    writeln!(out)
}
