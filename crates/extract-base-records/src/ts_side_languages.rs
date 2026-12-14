//! `TS_SIDE_LANGUAGES`: the languages the kernel does not extract.

use ::shared_model::Language;

/// Every known language not in `KERNEL_LANGUAGES`, in `Language` declaration order (`Unknown` is in neither list).
/// The fork handles these on its TypeScript side (`src/extraction/languages/`, the per-format extractors beside it
/// such as svelte, vue, razor, liquid, astro and cfml, and file-level tracking only for some, such as yaml and
/// twig), so each needs Rust-side handling of its own; `extract_file` reports them as `KernelError::Unsupported`.
/// `extract_markup_file` extracts twenty-one of them: ArkTS, razor, svelte, vue, astro, liquid, Pascal, Objective-C,
/// Nix, yaml, twig, xml, properties, cfml, cfscript, cfquery, COBOL, VB.NET, Erlang, Solidity and Terraform.
pub const TS_SIDE_LANGUAGES: [Language; 21] = [
    Language::Arkts,
    Language::Razor,
    Language::Svelte,
    Language::Vue,
    Language::Astro,
    Language::Liquid,
    Language::Pascal,
    Language::Objc,
    Language::Solidity,
    Language::Nix,
    Language::Yaml,
    Language::Twig,
    Language::Xml,
    Language::Properties,
    Language::Cfml,
    Language::Cfscript,
    Language::Cfquery,
    Language::Cobol,
    Language::Vbnet,
    Language::Erlang,
    Language::Terraform,
];
