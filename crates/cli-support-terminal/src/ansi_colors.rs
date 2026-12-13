//! The ANSI colour palette.

use super::colors::Colors;

/// The fork's escape sequences (`src/bin/codegraph.ts:184-196` at `4fdda779`).
pub const ANSI_COLORS: Colors = Colors {
    reset: "\x1b[0m",
    bold: "\x1b[1m",
    dim: "\x1b[2m",
    red: "\x1b[31m",
    green: "\x1b[32m",
    yellow: "\x1b[33m",
    blue: "\x1b[34m",
    cyan: "\x1b[36m",
    white: "\x1b[37m",
    gray: "\x1b[90m",
};
