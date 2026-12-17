//! `module_config_languages`: the languages whose imports the changed config files govern.

use ::shared_model::Language;

use resolve_base_paths_import::is_esm_language;

/// The languages whose imports the `changed` config paths govern, by each path's last segment (fork 4fdda779
/// src/resolution/index.ts:346-355): Go for `go.mod`, Rust for `Cargo.toml`, C then C++ for `compile_commands.json`,
/// and the ES-module languages (`is_esm_language`, in `Language::ALL` order) for any other file. Each language once,
/// in the order first reached.
pub fn module_config_languages(changed: &[String]) -> Vec<Language> {
    let mut languages = Vec::new();
    for rel in changed {
        let governed: Vec<Language> = match rel.rsplit('/').next() {
            Some("go.mod") => vec![Language::Go],
            Some("Cargo.toml") => vec![Language::Rust],
            Some("compile_commands.json") => vec![Language::C, Language::Cpp],
            _ => Language::ALL
                .iter()
                .copied()
                .filter(|l| is_esm_language(*l))
                .collect(),
        };
        for language in governed {
            if !languages.contains(&language) {
                languages.push(language);
            }
        }
    }
    languages
}
