//! `SymbolAnswer`: one symbol of Xiu's A1 answer.

/// One symbol as A1 answers it: its id, name, kind, file and indexed lines, the byte span of its text in the file's
/// raw disk bytes, the file's disk hash, and its source. A symbol on a stale file is caught up first; when that misses
/// the call's time bound the answer is `stale: true` with the disk hash and no source (server spec rule 36) and, in the
/// tools lane's reading, no lines or byte offsets, since the indexed lines no longer locate the text on disk.
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolAnswer {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub file: String,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
    pub start_byte: Option<usize>,
    pub end_byte: Option<usize>,
    pub hash: String,
    pub stale: bool,
    pub source: Option<String>,
}
