//! `KERNEL_LANGUAGES`: the languages the parsing kernel extracts.

use ::shared_model::Language;

/// The languages the kernel has a walker for, in the order of its own list (`::kernel::langs::LANGUAGES`). `extract_file` takes these; every other language needs a
/// TypeScript-side extractor's Rust form (`TS_SIDE_LANGUAGES`).
pub const KERNEL_LANGUAGES: [Language; 20] = [
    Language::Typescript,
    Language::Tsx,
    Language::Javascript,
    Language::Jsx,
    Language::Java,
    Language::Python,
    Language::Go,
    Language::C,
    Language::Cpp,
    Language::Rust,
    Language::Csharp,
    Language::Ruby,
    Language::Php,
    Language::Swift,
    Language::Kotlin,
    Language::R,
    Language::Lua,
    Language::Luau,
    Language::Scala,
    Language::Dart,
];
