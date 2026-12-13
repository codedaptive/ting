//! `vue_file_language`: the language a routes file is read as (fork frameworks/vue-router.ts:209-213).

use ::shared_model::Language;

/// Vue for `.vue`, TypeScript for `.ts`, `.mts` and `.cts`, JavaScript for anything else.
pub(crate) fn vue_file_language(file_path: &str) -> Language {
    if file_path.ends_with(".vue") {
        Language::Vue
    } else if [".ts", ".mts", ".cts"].iter().any(|ext| file_path.ends_with(ext)) {
        Language::Typescript
    } else {
        Language::Javascript
    }
}
