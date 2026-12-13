use crate::regexp_group::RegexpGroup;
use std::collections::BTreeMap;

/// Syntax state for grep-core.ts's `new RegExp`, following V8 `ParserImpl`.
/// UTF-16 units matter for Annex B character-class ranges; no matcher is built.
pub(super) struct RegexpParser {
    pub(super) input: Vec<u16>,
    pub(super) position: usize,
    pub(super) captures: usize,
    pub(super) total_captures: usize,
    pub(super) has_names: bool,
    pub(super) groups: Vec<RegexpGroup>,
    pub(super) names: BTreeMap<String, Vec<usize>>,
    pub(super) references: Vec<String>,
}
