//! `script_language`: the language a script file's imports resolve as (4fdda779 frameworks/react.ts:2065-2067).

use ::shared_model::Language;

/// TSX for `.tsx`, TypeScript for `.ts`, `.mts` and `.cts`, JSX for `.jsx`, JavaScript for anything else.
pub fn script_language(file_path: &str) -> Language {
    if file_path.ends_with(".tsx") {
        Language::Tsx
    } else if [".ts", ".mts", ".cts"]
        .iter()
        .any(|ext| file_path.ends_with(ext))
    {
        Language::Typescript
    } else if file_path.ends_with(".jsx") {
        Language::Jsx
    } else {
        Language::Javascript
    }
}
