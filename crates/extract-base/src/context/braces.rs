use crate::cppmacro::{scan_cpp_brace_scopes, CppBraceScopes, NestedIntervals};
use std::collections::HashSet;

/// The scan reads UTF-16 offsets; `utf16_at` maps each UTF-8 byte offset of the parsed source (and its end), the
/// unit the layer answers in, to its UTF-16 offset.
pub struct CppBraceState {
    pub scopes: CppBraceScopes,
    /// Class-like bodies opened as scopes during the walk, each holding its node ID.
    pub class_scopes: NestedIntervals<String>,
    pub class_scope_ids: HashSet<String>,
    pub utf16_at: Vec<usize>,
}

impl CppBraceState {
    /// `None` when the source's braces don't balance; then the tree's own scopes stand.
    pub(crate) fn scan(source: &str) -> Option<Self> {
        let units: Vec<u16> = source.encode_utf16().collect();
        let scopes = scan_cpp_brace_scopes(&units)?;
        let mut utf16_at = Vec::with_capacity(source.len() + 1);
        let mut offset = 0;
        for c in source.chars() {
            utf16_at.extend(std::iter::repeat_n(offset, c.len_utf8()));
            offset += c.len_utf16();
        }
        utf16_at.push(offset);
        Some(Self {
            scopes,
            class_scopes: NestedIntervals::new(),
            class_scope_ids: Default::default(),
            utf16_at,
        })
    }
}
