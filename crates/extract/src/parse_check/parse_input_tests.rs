// codechi:test rit
use super::parse_input::parse_input;
use super::UnsupportedReason::{self, NotParsed, SeveralTrees};
use ::extract_base::tree_sitter::ParseEncoding::{self, Utf16, Utf8};
use ::shared::Language;

/// One route: the expected encoding (or reason), and the text the grammar is handed when the row pins it.
struct Row {
    path: &'static str,
    content: &'static str,
    language: Language,
    expected: Result<ParseEncoding, UnsupportedReason>,
    text: Option<&'static str>,
}

const fn row(path: &'static str, language: Language, expected: Result<ParseEncoding, UnsupportedReason>) -> Row {
    Row { path, content: "x\n", language, expected, text: None }
}

#[test]
fn parse_input_routes_each_language_as_the_indexer() {
    let rows = [
        row("a.py", Language::Python, Ok(Utf8)),
        row("a.ts", Language::Typescript, Ok(Utf8)),
        row("a.c", Language::C, Ok(Utf8)),
        Row {
            path: "A.cs",
            content: "class A {\n#if X\n  void F() {}\n#endif\n}\n",
            language: Language::Csharp,
            expected: Ok(Utf8),
            text: Some("class A {\n     \n  void F() {}\n      \n}\n"),
        },
        row("a.ets", Language::Arkts, Ok(Utf16)),
        row("a.cbl", Language::Cobol, Ok(Utf16)),
        row("a.erl", Language::Erlang, Ok(Utf16)),
        row("a.nix", Language::Nix, Ok(Utf16)),
        Row {
            path: "a.pas",
            content: "  else raise\n  end;\n",
            language: Language::Pascal,
            expected: Ok(Utf16),
            text: Some("  else ;    \n  end;\n"),
        },
        row("a.dfm", Language::Pascal, Err(SeveralTrees)),
        row("a.sol", Language::Solidity, Ok(Utf16)),
        row("a.tf", Language::Terraform, Ok(Utf16)),
        row("a.vb", Language::Vbnet, Ok(Utf16)),
        Row {
            path: "a.m",
            content: "// x\nNS_ASSUME_NONNULL_END\n",
            language: Language::Objc,
            expected: Ok(Utf16),
            text: Some("// x\n                     \n"),
        },
        row("a.cfq", Language::Cfquery, Ok(Utf16)),
        Row { content: "component {}\n", ..row("a.cfc", Language::Cfml, Ok(Utf16)) },
        Row { content: "<cfcomponent></cfcomponent>", ..row("a.cfc", Language::Cfml, Err(SeveralTrees)) },
        Row { content: "function f() {}\n", ..row("a.cfs", Language::Cfscript, Ok(Utf16)) },
        Row { content: "<cfset x = 1>", ..row("a.cfs", Language::Cfscript, Err(SeveralTrees)) },
        row("App.svelte", Language::Svelte, Err(SeveralTrees)),
        row("App.vue", Language::Vue, Err(SeveralTrees)),
        row("a.astro", Language::Astro, Err(SeveralTrees)),
        row("a.razor", Language::Razor, Err(SeveralTrees)),
        row("a.liquid", Language::Liquid, Err(SeveralTrees)),
        row("a.xml", Language::Xml, Err(SeveralTrees)),
        row("a.yaml", Language::Yaml, Err(NotParsed)),
        row("a.unknown", Language::Unknown, Err(NotParsed)),
    ];
    let mut failed = Vec::new();
    for row in &rows {
        let answer = parse_input(row.path, row.content, row.language);
        let encoding = answer.as_ref().map(|(_, _, encoding)| *encoding).map_err(|reason| *reason);
        let text_ok = match (&answer, row.text) {
            (Ok((_, text, _)), Some(want)) => text == want && text.len() == row.content.len(),
            _ => true,
        };
        if encoding != row.expected || !text_ok {
            failed.push(format!("{} {:?}: {:?}", row.path, row.language, answer.map(|(_, text, e)| (text, e))));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
