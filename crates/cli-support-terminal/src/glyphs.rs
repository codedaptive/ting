//! The glyph set of the command line's output.

use super::clack_symbols::{ClackSymbols, ASCII_CLACK, UNICODE_CLACK};
use super::plain_colors::PLAIN_COLORS;
use super::colors::Colors;

/// The symbols the command line prints. The glyph keys are one of two sets: `UNICODE_GLYPHS`, or `ASCII_GLYPHS` for
/// a terminal not known to show UTF-8 (`supports_unicode`). The fork's `Glyphs`, every key kept, plus `clack`, which
/// is chosen apart (`clack_symbols_for`), as its field doc says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glyphs {
    /// Palette used by printers; `glyphs_for_terminal` chooses it once for process output.
    pub colors: Colors,
    pub ok: &'static str,
    pub err: &'static str,
    pub info: &'static str,
    pub warn: &'static str,
    pub spinner: [&'static str; 6],
    pub bar_filled: &'static str,
    pub bar_empty: &'static str,
    pub rail: &'static str,
    pub phase_done: &'static str,
    pub dash: &'static str,
    pub h_line: &'static str,
    pub tree_branch: &'static str,
    pub tree_last: &'static str,
    pub tree_pipe: &'static str,
    /// clack's symbol set for the `clack_*` printers, chosen apart from the glyphs above: clack decides with
    /// `is-unicode-supported`, which reads neither `CCTING_ASCII` nor `CCTING_UNICODE`.
    pub clack: ClackSymbols,
}

/// The fork's `ASCII_GLYPHS`: 7-bit ASCII only, the same keys and spinner frame count as `UNICODE_GLYPHS`; its
/// `clack` is clack's own fallback set, which keeps two non-ASCII symbols (`ASCII_CLACK`).
pub const ASCII_GLYPHS: Glyphs = Glyphs {
    colors: PLAIN_COLORS,
    ok: "[OK]",
    err: "[ERR]",
    info: "[i]",
    warn: "[!]",
    spinner: [".", "*", "+", "x", "o", "O"],
    bar_filled: "#",
    bar_empty: "-",
    rail: "|",
    phase_done: "*",
    dash: "-",
    h_line: "-",
    tree_branch: "|-- ",
    tree_last: "`-- ",
    tree_pipe: "|   ",
    clack: ASCII_CLACK,
};

/// The fork's `UNICODE_GLYPHS`, with clack's Unicode symbols.
pub const UNICODE_GLYPHS: Glyphs = Glyphs {
    colors: PLAIN_COLORS,
    ok: "✓",
    err: "✗",
    info: "ℹ",
    warn: "⚠",
    spinner: ["·", "✢", "✳", "✶", "✻", "✽"],
    bar_filled: "█",
    bar_empty: "░",
    rail: "│",
    phase_done: "◆",
    dash: "—",
    h_line: "─",
    tree_branch: "├── ",
    tree_last: "└── ",
    tree_pipe: "│   ",
    clack: UNICODE_CLACK,
};
