//! What a navigation command says when it finds no initialized index.

use ::shared::PROGRAM_NAME;
use ::store::location::DEFAULT_INDEX_DIR;
use std::path::Path;

/// The sentence a navigation command prints after the error glyph when no initialized index lies at or above
/// `start`: `node`'s Ting-isn't-available guidance, or every other command's `Ting not initialized in
/// <start>`.
pub fn not_initialized_text(command: &str, start: &Path) -> String {
    let path = start.display();
    match command {
        "node" => format!("Ting isn't available here — no {DEFAULT_INDEX_DIR}/ index exists in {path}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable Ting with '{PROGRAM_NAME} init'.)"),
        _ => format!("Ting not initialized in {path}"),
    }
}
