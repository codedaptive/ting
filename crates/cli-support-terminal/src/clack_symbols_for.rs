//! clack's symbol set for a terminal.

use super::supports_unicode::supports_unicode;
use super::clack_symbols::ClackSymbols;
use super::clack_symbols::ASCII_CLACK;
use super::clack_symbols::UNICODE_CLACK;

/// `UNICODE_CLACK` when `supports_unicode` says yes with `CCTING_ASCII` and `CCTING_UNICODE` read as unset,
/// else `ASCII_CLACK`; `env` reads one environment variable and `windows` is whether this is Windows. clack decides
/// with `is-unicode-supported` (`@clack/prompts` 1.3.0), which reads neither of those two names.
pub fn clack_symbols_for(env: &dyn Fn(&str) -> Option<String>, windows: bool) -> ClackSymbols {
    let clack_env = |name: &str| match name {
        "CCTING_ASCII" | "CCTING_UNICODE" => None,
        _ => env(name),
    };
    if supports_unicode(&clack_env, windows) {
        UNICODE_CLACK
    } else {
        ASCII_CLACK
    }
}
