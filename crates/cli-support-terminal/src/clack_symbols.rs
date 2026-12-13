//! The symbols clack's prompts print.

/// One of clack's two symbol sets (`@clack/prompts` 1.3.0, as the fork at `4fdda779` uses): `UNICODE_CLACK`, or
/// `ASCII_CLACK` where clack's `is-unicode-supported` says no. The frame that `clack_intro`, `clack_log`,
/// `clack_note` and `clack_outro` draw with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClackSymbols {
    /// Opens the frame (`clack_intro`).
    pub bar_start: &'static str,
    /// The frame's vertical rail.
    pub bar: &'static str,
    /// Closes the frame (`clack_outro`).
    pub bar_end: &'static str,
    /// Marks a note's title.
    pub step_submit: &'static str,
    /// Marks an info log line.
    pub info: &'static str,
    /// Marks a success log line.
    pub success: &'static str,
    /// Marks a warning log line.
    pub warn: &'static str,
    /// Marks an error log line.
    pub error: &'static str,
    /// A note box's horizontal edge.
    pub bar_h: &'static str,
    /// A note box's top-right corner.
    pub corner_top_right: &'static str,
    /// Joins a note box's bottom edge to the rail.
    pub connect_left: &'static str,
    /// A note box's bottom-right corner.
    pub corner_bottom_right: &'static str,
}

/// clack's symbols for a terminal without Unicode (`@clack/prompts` 1.3.0). Not 7-bit ASCII: clack keeps `—`
/// (U+2014) for `bar_end` and `•` (U+2022) for `info`.
pub const ASCII_CLACK: ClackSymbols = ClackSymbols {
    bar_start: "T",
    bar: "|",
    bar_end: "—",
    step_submit: "o",
    info: "•",
    success: "*",
    warn: "!",
    error: "x",
    bar_h: "-",
    corner_top_right: "+",
    connect_left: "+",
    corner_bottom_right: "+",
};

/// clack's Unicode symbols (`@clack/prompts` 1.3.0).
pub const UNICODE_CLACK: ClackSymbols = ClackSymbols {
    bar_start: "┌",
    bar: "│",
    bar_end: "└",
    step_submit: "◇",
    info: "●",
    success: "◆",
    warn: "▲",
    error: "■",
    bar_h: "─",
    corner_top_right: "╮",
    connect_left: "├",
    corner_bottom_right: "╯",
};
