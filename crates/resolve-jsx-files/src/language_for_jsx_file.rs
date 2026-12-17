//! `language_for_jsx_file`: the language a JSX file's imports are read as (4fdda779
//! callback-synthesizer.ts:2059-2066).

use ::shared_model::Language;

/// `.tsx`, then `.ts`, `.cts` or `.mts`, then `.jsx`, `.vue` and `.svelte`; anything else is JavaScript.
pub fn language_for_jsx_file(file: &str) -> Language {
    let typescript = [".ts", ".cts", ".mts"].iter().any(|ext| file.ends_with(ext));
    if file.ends_with(".tsx") {
        Language::Tsx
    } else if typescript {
        Language::Typescript
    } else if file.ends_with(".jsx") {
        Language::Jsx
    } else if file.ends_with(".vue") {
        Language::Vue
    } else if file.ends_with(".svelte") {
        Language::Svelte
    } else {
        Language::Javascript
    }
}
