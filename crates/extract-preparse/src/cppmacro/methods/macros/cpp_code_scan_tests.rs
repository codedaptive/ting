// codechi:test rit
use std::collections::HashSet;

use super::cpp_code_scan;
use ::source_files::js::js_view;

fn scan(text: &str, names: Option<&[&str]>) -> (Vec<String>, Vec<usize>) {
    let units: Vec<u16> = text.encode_utf16().collect();
    let names: Option<HashSet<String>> = names.map(|n| n.iter().map(|s| s.to_string()).collect());
    let (directives, words) = cpp_code_scan(&units, &js_view(&units), names.as_ref());
    (directives.iter().map(|&(s, e)| String::from_utf16_lossy(&units[s..e])).collect(), words.iter().map(|w| w.0).collect())
}

#[test]
fn reads_directives_with_continuations_and_comments() {
    let text = "#define A(x) \\\n  x\nint y;\n  # undef A /* a\n b */\n#if B\n";
    let (directives, _) = scan(text, None);
    assert_eq!(directives, vec!["#define A(x) \\\n  x", "# undef A /* a\n b */", "#if B"]);
}

#[test]
fn skips_comments_and_literals() {
    let text = "/*\n#define C(x) x\n*/\n// #define D(x) \\\n#define E(x)\nconst char* s = \"#define F\";\n";
    assert!(scan(text, None).0.is_empty());
    let raw = "auto r = R\"x(\n#define G(y) y\n)x\";\nchar c = '#';\n";
    assert!(scan(raw, None).0.is_empty());
}

#[test]
fn finds_the_named_words_in_code_only() {
    let text = "M(a) /* M */ \"M\" xM M_ M\n#define M(x) x\nint n = 1'000; M(b)";
    assert_eq!(scan(text, Some(&["M"])).1, vec![0, 23, 55]);
}

#[test]
fn a_quote_after_a_word_still_opens_a_literal() {
    // `u8'a'` style: the word ends at the quote, so the quote opens a literal and `M` inside is skipped.
    let text = "L'M' M";
    assert_eq!(scan(text, Some(&["M"])).1, vec![5]);
}
