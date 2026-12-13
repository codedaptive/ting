//! `EXTENSION_MAP`: file extension to language, the fork's `EXTENSION_MAP` (`src/extraction/grammars.ts`).

use shared_model::Language;

/// Each lowercase extension, with its dot, and the language it is parsed as, in the fork's order. The single source
/// of "should this file be indexed" (`is_source_file`) and of path-only detection (`detect_language`).
pub const EXTENSION_MAP: [(&str, Language); 78] = [
    (".ts", Language::Typescript),
    (".tsx", Language::Tsx),
    // ESM/CJS TypeScript modules parse as TypeScript (no JSX).
    (".mts", Language::Typescript),
    (".cts", Language::Typescript),
    // ArkTS (HarmonyOS): its own grammar; a plain `.ts` in an ArkTS project stays TypeScript.
    (".ets", Language::Arkts),
    (".js", Language::Javascript),
    (".mjs", Language::Javascript),
    (".cjs", Language::Javascript),
    // SAP HANA XS Classic server-side JavaScript.
    (".xsjs", Language::Javascript),
    (".xsjslib", Language::Javascript),
    (".jsx", Language::Jsx),
    (".py", Language::Python),
    (".pyw", Language::Python),
    (".go", Language::Go),
    (".rs", Language::Rust),
    (".java", Language::Java),
    (".c", Language::C),
    // Could be C++ or Objective-C too: `detect_language` decides from the source when it has it.
    (".h", Language::C),
    (".cpp", Language::Cpp),
    (".cc", Language::Cpp),
    (".cxx", Language::Cpp),
    (".hpp", Language::Cpp),
    (".hxx", Language::Cpp),
    (".cs", Language::Csharp),
    // ASP.NET Razor / Blazor markup.
    (".cshtml", Language::Razor),
    (".razor", Language::Razor),
    (".php", Language::Php),
    // Drupal's PHP extensions. `.inc` is Pascal's include extension too: `detect_language` decides by content.
    (".module", Language::Php),
    (".install", Language::Php),
    (".theme", Language::Php),
    (".inc", Language::Php),
    // YAML and Twig: file-level tracking only.
    (".yml", Language::Yaml),
    (".yaml", Language::Yaml),
    (".twig", Language::Twig),
    (".rb", Language::Ruby),
    (".rake", Language::Ruby),
    (".swift", Language::Swift),
    (".kt", Language::Kotlin),
    (".kts", Language::Kotlin),
    (".dart", Language::Dart),
    (".liquid", Language::Liquid),
    (".svelte", Language::Svelte),
    (".vue", Language::Vue),
    (".astro", Language::Astro),
    (".r", Language::R),
    (".pas", Language::Pascal),
    (".dpr", Language::Pascal),
    (".dpk", Language::Pascal),
    (".lpr", Language::Pascal),
    (".dfm", Language::Pascal),
    (".fmx", Language::Pascal),
    (".scala", Language::Scala),
    (".sc", Language::Scala),
    (".lua", Language::Lua),
    (".luau", Language::Luau),
    (".m", Language::Objc),
    (".mm", Language::Objc),
    (".sol", Language::Solidity),
    // CFML: `.cfc`/`.cfm` take the tag-aware grammar; `.cfs` is pure CFScript.
    (".cfc", Language::Cfml),
    (".cfm", Language::Cfml),
    (".cfs", Language::Cfscript),
    // Metal Shading Language is close to C++14, and CUDA is C++ plus a few constructs the fork blanks before
    // parsing: the C++ grammar extracts both.
    (".metal", Language::Cpp),
    (".cu", Language::Cpp),
    (".cuh", Language::Cpp),
    (".nix", Language::Nix),
    // XML: file-level tracking; MyBatis mappers yield SQL-statement nodes.
    (".xml", Language::Xml),
    (".cbl", Language::Cobol),
    (".cob", Language::Cobol),
    (".cobol", Language::Cobol),
    (".cpy", Language::Cobol),
    (".vb", Language::Vbnet),
    (".erl", Language::Erlang),
    (".hrl", Language::Erlang),
    // `.app`/`.app.src` resource files are routed by `is_erlang_app_file`: `.src` is too generic for this map.
    (".escript", Language::Erlang),
    // Spring `application*.properties`.
    (".properties", Language::Properties),
    // Terraform / OpenTofu.
    (".tf", Language::Terraform),
    (".tfvars", Language::Terraform),
    (".tofu", Language::Terraform),
];
