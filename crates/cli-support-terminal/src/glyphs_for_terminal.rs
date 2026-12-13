//! The glyph set and colours this process prints with.

use super::ansi_colors_enabled::ansi_colors_enabled;
use super::clack_symbols_for::clack_symbols_for;
use super::supports_unicode::supports_unicode;
use super::glyphs::Glyphs;
use super::ansi_colors::ANSI_COLORS;
use super::glyphs::ASCII_GLYPHS;
use super::plain_colors::PLAIN_COLORS;
use super::glyphs::UNICODE_GLYPHS;
use std::io::IsTerminal;
use std::sync::OnceLock;

/// Keeps the `supports_unicode` glyph set and palette for the run. Colour uses the process
/// argv, not the stripped dispatch args (fork `src/bin/codegraph.ts:86-88` at `4fdda779`).
/// Piped stdout is plain unless a higher-priority flag or environment setting enables colour;
/// `ansi_colors_enabled` specifies the precedence. The `clack` symbols are chosen apart, by
/// `clack_symbols_for`.
pub fn glyphs_for_terminal() -> &'static Glyphs {
    static CHOSEN: OnceLock<Glyphs> = OnceLock::new();
    CHOSEN.get_or_init(|| {
        let env = |name: &str| std::env::var(name).ok();
        let base = if supports_unicode(&env, cfg!(windows)) {
            UNICODE_GLYPHS
        } else {
            ASCII_GLYPHS
        };
        Glyphs {
            clack: clack_symbols_for(&env, cfg!(windows)),
            colors: if ansi_colors_enabled(
                &std::env::args().collect::<Vec<_>>(),
                &env,
                std::io::stdout().is_terminal(),
            ) {
                ANSI_COLORS
            } else {
                PLAIN_COLORS
            },
            ..base
        }
    })
}
