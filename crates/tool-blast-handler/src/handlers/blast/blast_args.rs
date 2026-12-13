//! `BlastArgs`: one blast call's inputs once the handler has checked their types.

use serde_json::Value;
use tool_support::queries_shared::ChangedSet;

/// The fork's `BlastArgs` (blast/index.ts): each input as the call gave it, its value checked by `check_blast`.
/// `None` is absent (a JSON null included).
#[derive(Debug, Clone, Default)]
pub struct BlastArgs {
    /// Git ref to compare against; absent compares the working tree with `HEAD`.
    pub base: Option<String>,
    /// A positive number, as a JSON string or number, or `all`/`full`/`max`; absent is 2.
    pub depth: Option<Value>,
    /// `text`, `markdown` or `json`; absent is text.
    pub format: Option<String>,
    /// Leave out dependents reached only through questionable (name-matched) call edges.
    pub strict: bool,
    /// The session's focus as it applies to this index; set only for a session that has one, which splits the
    /// report's dependents into inside and outside the focus.
    pub focus: Option<BlastFocus>,
}

/// The fork's `BlastArgs.focus`: `prefixes` is the membership rule (`None` when the focus holds the whole index, so
/// nothing is outside it), `dirs` names the focus in the "Outside focus" heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlastFocus {
    /// The index-relative prefixes a dependent must sit under to be inside the focus.
    pub prefixes: Option<Vec<String>>,
    /// The focus directories, joined with ", ".
    pub dirs: String,
}

/// What `check_blast` read and checked outside the one-state read: the answer's format, the walk depth and the
/// diff, so the read itself only walks the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckedBlast {
    /// `text`, `markdown` or `json`.
    pub format: &'static str,
    /// The walk's depth limit; `None` for the full closure.
    pub depth: Option<u32>,
    /// The changed files and the comparison they were read from.
    pub diff: ChangedSet,
}
