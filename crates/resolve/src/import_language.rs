use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::source_files::detect_language;

pub(crate) fn import_language(ctx: &dyn ResolutionContext, file: &str) -> Option<Language> {
    use Language::*;
    let language = match detect_language(file, None, None, None) {
        Unknown => ctx
            .read_file(file)
            .map(|text| detect_language(file, Some(&text), None, None))?,
        language => language,
    };
    match language {
        lang @ (Typescript | Javascript | Tsx | Jsx | Arkts | Svelte | Vue | Astro | Python
        | Rust) => Some(lang),
        _ => None,
    }
}
