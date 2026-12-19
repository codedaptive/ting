//! `Language`: the languages CodeGraph supports (its `LANGUAGES` list), plus `Unknown`.

string_enum! {
    /// A source language, or `Unknown` for a file CodeGraph does not recognise.
    pub enum Language {
        Typescript => "typescript",
        Javascript => "javascript",
        Tsx => "tsx",
        Jsx => "jsx",
        Arkts => "arkts",
        Python => "python",
        Go => "go",
        Rust => "rust",
        Java => "java",
        C => "c",
        Cpp => "cpp",
        Csharp => "csharp",
        Razor => "razor",
        Php => "php",
        Ruby => "ruby",
        Swift => "swift",
        Kotlin => "kotlin",
        Dart => "dart",
        Svelte => "svelte",
        Vue => "vue",
        Astro => "astro",
        Liquid => "liquid",
        Pascal => "pascal",
        Scala => "scala",
        Lua => "lua",
        Luau => "luau",
        Objc => "objc",
        R => "r",
        Solidity => "solidity",
        Nix => "nix",
        Yaml => "yaml",
        Twig => "twig",
        Xml => "xml",
        Properties => "properties",
        Cfml => "cfml",
        Cfscript => "cfscript",
        Cfquery => "cfquery",
        Cobol => "cobol",
        Vbnet => "vbnet",
        Erlang => "erlang",
        Terraform => "terraform",
        Unknown => "unknown",
    }
}

impl Default for Language {
    fn default() -> Self {
        Language::Unknown
    }
}
