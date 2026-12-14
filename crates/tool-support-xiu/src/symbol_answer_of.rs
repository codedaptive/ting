//! `symbol_answer_of`: one indexed node as a Xiu symbol answer.

use crate::{byte_range, SymbolAnswer, SymbolId};
use shared_model::Node;

/// The answer for `node` in a file whose disk hash is `hash`. With the file's raw disk `bytes` (a fresh file) it
/// carries the node's lines, the byte span of its text in those bytes (`byte_range` of its stored lines and UTF-16
/// columns) and, when `with_source`, that span's text. With no bytes (a file still stale after the catch-up) it is
/// `stale: true` with no source (server spec rule 36) and, in the tools lane's reading, no lines or bytes, since the
/// stored lines no longer locate the text on disk. The id is `<file>::<qualified name>` (rule 34).
pub fn symbol_answer_of(node: &Node, bytes: Option<&[u8]>, hash: &str, with_source: bool) -> SymbolAnswer {
    let span = bytes.map(|bytes| {
        let (start, end) = byte_range(bytes, node.start_line, node.start_column, node.end_line, node.end_column);
        (start, end, String::from_utf8_lossy(&bytes[start..end]).into_owned())
    });
    SymbolAnswer {
        id: SymbolId { file: node.file_path.clone(), qualified_name: node.qualified_name.clone() }.to_string(),
        name: node.name.clone(),
        kind: node.kind.to_string(),
        file: node.file_path.clone(),
        start_line: bytes.map(|_| node.start_line),
        end_line: bytes.map(|_| node.end_line),
        start_byte: span.as_ref().map(|(start, _, _)| *start),
        end_byte: span.as_ref().map(|(_, end, _)| *end),
        hash: hash.into(),
        stale: bytes.is_none(),
        source: span.filter(|_| with_source).map(|(_, _, source)| source),
    }
}
