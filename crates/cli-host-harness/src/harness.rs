//! `Harness`: an agent harness install can wire Ting into.

/// The harnesses install knows, in the order it detects, lists and wires them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harness {
    Claude,
    Codex,
    Grok,
    /// Only old install records can name Cursor.
    Cursor,
}

impl Harness {
    pub const ALL: [Harness; 3] = [Harness::Claude, Harness::Codex, Harness::Grok];

    /// The harness's name on the command line and in the manifest.
    pub fn id(self) -> &'static str {
        match self {
            Harness::Claude => "claude",
            Harness::Codex => "codex",
            Harness::Grok => "grok",
            Harness::Cursor => "cursor",
        }
    }

    /// The harness an active target id names.
    pub fn from_id(id: &str) -> Option<Harness> {
        Harness::ALL.into_iter().find(|harness| harness.id() == id)
    }
}
