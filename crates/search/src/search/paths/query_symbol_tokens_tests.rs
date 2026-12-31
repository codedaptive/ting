// codechi:test zut
//! `query_symbol_tokens`.

use std::collections::HashSet;

use super::query_symbol_tokens::query_symbol_tokens;

#[test]
fn keeps_precise_symbol_tokens_and_skips_words_and_file_names() {
    let basenames: HashSet<String> = ["editoroptions.ts".to_string()].into();
    let tokens = [
        "editorOptions.ts",
        "clampedInt()",
        "`cursorStyleFromString()`",
        "options",
        "Engine::ServeHTTP",
        "SQLCompiler.as_sql,",
        "_private",
        "ab",
        "$el",
        "a-b",
        "Foo",
    ];
    assert_eq!(
        query_symbol_tokens(&tokens, &basenames),
        vec![
            "clampedInt",
            "cursorStyleFromString",
            "Engine::ServeHTTP",
            "SQLCompiler.as_sql",
            "_private",
            "$el",
            "Foo"
        ]
    );
}

#[test]
fn caps_at_16_distinct_tokens() {
    let words: Vec<String> = (0..20).map(|i| format!("Sym{i}")).collect();
    let mut tokens: Vec<&str> = vec!["Sym0"];
    tokens.extend(words.iter().map(String::as_str));
    assert_eq!(query_symbol_tokens(&tokens, &HashSet::new()).len(), 16);
}
