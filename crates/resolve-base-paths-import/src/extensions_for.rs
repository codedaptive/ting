//! `extensions_for`: the suffixes tried after an import path, in order (fork `EXTENSION_RESOLUTION`).

use ::shared_model::Language;

/// The suffixes a specifier written in `language` may be missing, in the order they are tried: file extensions, then
/// `/index.*` files; for C and C++, header then source extensions; for Python, a module then a package. Empty for a
/// language this resolver does not read (its own feature).
pub fn extensions_for(language: Language) -> &'static [&'static str] {
    match language {
        // `/index.jsx` last, as tsc probes a directory.
        Language::Typescript => &[
            ".ts",
            ".tsx",
            ".d.ts",
            ".js",
            ".jsx",
            "/index.ts",
            "/index.tsx",
            "/index.js",
            "/index.jsx",
        ],
        // `/Index.ets` is ohpm's module-entry convention.
        Language::Arkts => &[
            ".ets",
            ".ts",
            ".d.ts",
            ".js",
            "/Index.ets",
            "/index.ets",
            "/index.ts",
            "/index.js",
        ],
        // JavaScript first, so a `helpers.ts` beside `helpers.js` doesn't take its importers; never `.d.ts`.
        Language::Javascript => &[
            ".js",
            ".jsx",
            ".mjs",
            ".cjs",
            ".xsjs",
            ".xsjslib",
            ".ts",
            ".tsx",
            "/index.js",
            "/index.jsx",
            "/index.ts",
            "/index.tsx",
        ],
        Language::Tsx => &[
            ".tsx",
            ".ts",
            ".d.ts",
            ".js",
            ".jsx",
            "/index.tsx",
            "/index.ts",
            "/index.js",
            "/index.jsx",
        ],
        Language::Jsx => &[
            ".jsx",
            ".js",
            ".tsx",
            ".ts",
            "/index.jsx",
            "/index.js",
            "/index.tsx",
            "/index.ts",
        ],
        Language::Svelte => &[
            ".ts",
            ".js",
            ".svelte",
            ".tsx",
            ".jsx",
            "/index.ts",
            "/index.js",
            "/index.svelte",
        ],
        Language::Vue => &[
            ".ts",
            ".js",
            ".vue",
            ".tsx",
            ".jsx",
            "/index.ts",
            "/index.js",
            "/index.vue",
        ],
        Language::Astro => &[
            ".ts",
            ".js",
            ".astro",
            ".tsx",
            ".jsx",
            "/index.ts",
            "/index.js",
            "/index.astro",
        ],
        Language::C => &[".h", ".c"],
        Language::Cpp => &[".h", ".hpp", ".hxx", ".cpp", ".cc", ".cxx"],
        // The fork's row (import-resolver.ts:73). Python specifiers resolve through `resolve_python_module`, which
        // never reads this list.
        Language::Python => &[".py", "/__init__.py"],
        _ => &[],
    }
}
