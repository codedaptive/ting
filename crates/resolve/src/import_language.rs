use ::shared::Language;
use ::source_files::detect_language;

pub(crate) fn import_language(file: &str) -> Option<Language> {
    use Language::*;
    match detect_language(file, None, None, None) {
        lang @ (Typescript | Javascript | Tsx | Jsx | Arkts | Svelte | Vue | Astro | Python | Rust) => Some(lang),
        _ => None,
    }
}
