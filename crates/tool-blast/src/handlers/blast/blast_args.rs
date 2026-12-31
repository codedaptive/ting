//! `BlastArgs`: one blast call's inputs once the handler has checked their types.

use super::BlastFocus;
use serde_json::Value;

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
    pub strict: bool,
    /// The session's focus as it applies to this index; set only for a session that has one, which splits the
    /// report's dependents into inside and outside the focus.
    pub focus: Option<BlastFocus>,
}
