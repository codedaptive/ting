//! The command line's colour palette.

/// The fork's `colors` object (`src/bin/codegraph.ts:184-208` at `4fdda779`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    pub reset: &'static str,
    pub bold: &'static str,
    pub dim: &'static str,
    pub red: &'static str,
    pub green: &'static str,
    pub yellow: &'static str,
    pub blue: &'static str,
    pub cyan: &'static str,
    pub white: &'static str,
    pub gray: &'static str,
}
