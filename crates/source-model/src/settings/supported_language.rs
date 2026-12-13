//! The fork's `isLanguageSupported`: 32 WASM grammar IDs and nine custom/file-level formats.

use shared_model::Language;

// Grammar availability, not EXTENSION_MAP membership: cfquery has no built-in extension.
const SUPPORTED: [Language; 41] = [
    Language::Typescript,
    Language::Tsx,
    Language::Javascript,
    Language::Jsx,
    Language::Python,
    Language::Go,
    Language::Rust,
    Language::Java,
    Language::C,
    Language::Cpp,
    Language::Csharp,
    Language::Php,
    Language::Ruby,
    Language::Swift,
    Language::Kotlin,
    Language::Dart,
    Language::Pascal,
    Language::Scala,
    Language::Lua,
    Language::R,
    Language::Luau,
    Language::Objc,
    Language::Cfml,
    Language::Cfscript,
    Language::Cfquery,
    Language::Cobol,
    Language::Vbnet,
    Language::Erlang,
    Language::Solidity,
    Language::Terraform,
    Language::Arkts,
    Language::Nix,
    Language::Svelte,
    Language::Vue,
    Language::Astro,
    Language::Liquid,
    Language::Razor,
    Language::Yaml,
    Language::Twig,
    Language::Xml,
    Language::Properties,
];

pub(super) fn supported_language(name: &str) -> Option<Language> {
    SUPPORTED.iter().copied().find(|language| language.as_str() == name)
}
