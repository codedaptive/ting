//! `currency_failure`: the failure text naming the changed files the index has not caught up with.

use shared::PROGRAM_NAME;

/// Paths the failure text lists before "and N more".
const LISTED_PATHS: usize = 5;

/// The fork's `currencyFailure`: `None` when `unsynced` is empty; else the text naming the count ("1 file" or
/// "N files"), the first `LISTED_PATHS` paths, ", and N more" past them, and what to do.
pub fn currency_failure(unsynced: &[String]) -> Option<String> {
    if unsynced.is_empty() {
        return None;
    }
    let listed = unsynced[..unsynced.len().min(LISTED_PATHS)].join(", ");
    let more = if unsynced.len() > LISTED_PATHS {
        format!(", and {} more", unsynced.len() - LISTED_PATHS)
    } else {
        String::new()
    };
    let noun = if unsynced.len() == 1 { "file" } else { "files" };
    Some(format!(
        "✗ the index has not caught up with {} {noun}: {listed}{more}. Let it sync (or run `{PROGRAM_NAME} sync`) and run again.",
        unsynced.len()
    ))
}
