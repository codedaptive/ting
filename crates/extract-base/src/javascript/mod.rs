//! JavaScript's and JSX's walker mappings and hooks, from languages/javascript.ts at 4fdda779. The helpers
//! javascript.ts shares with typescript.ts live in the typescript module.

mod javascript_hooks;
mod javascript_language;
mod javascript_metadata;

use ::shared_model::Language;

/// `language` is `Javascript` or `Jsx`: both parse with the JavaScript grammar, and it is the language the
/// walker stamps on nodes.
pub struct JavaScriptExtractor {
    pub language: Language,
}
