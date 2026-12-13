//! `TOKENS_SAVED_HELP`: the sentences the search, callers, node and explore descriptions carry (search, callers and
//! node end with them; explore puts them before its confidence note).

/// What the tokens-saved line says, how it is switched on and where the estimates go (server spec rule 29), shared
/// by every tool whose answer replaces reading (rule 24).
pub const TOKENS_SAVED_HELP: &str = "When the tokens-saved line is on, a text answer that replaces reading not yet credited in this session opens with `[ccting] saved ≈ N tokens (estimate)`: an estimate of the reading this answer replaced (the files holding the symbols it shows, at characters / 4, less the answer). It is off by default; `savings_line = true` in ~/.config/ccting/config.toml, CCTING_TOKENS_SAVED=1 or a session key turns it on. Every estimate is logged to ~/.local/state/ccting/savings.jsonl.";
