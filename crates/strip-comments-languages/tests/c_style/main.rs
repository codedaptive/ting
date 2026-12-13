//! The fork's `strip-cstyle-differential.test.ts`: the scanner against a character-level oracle (the fork's original
//! split-based loop), on fixed fixtures and a seeded random corpus. The oracle blanks a character to as many spaces
//! as it has bytes: this port keeps byte offsets where the fork kept UTF-16 offsets.

use strip_comments_languages::{strip_comments_for_regex, CommentLang};

mod oracle;
use oracle::oracle;

const FIXTURES: &[(&str, &str)] = &[
    (
        "plain code, no comments",
        "int main(void) {\n\treturn a / b;\n}\n",
    ),
    (
        "block comment",
        "int x; /* a comment\nspanning lines */ int y;\n",
    ),
    ("line comment", "int x; // trailing\nint y;\n"),
    (
        "comment markers inside string",
        "const char *s = \"/* not a comment */ // nor this\";\nint z;\n",
    ),
    (
        "string inside comment",
        "/* \"a string\" inside */ int q;\n",
    ),
    ("unterminated block comment", "int a;\n/* runs to the end"),
    (
        "unterminated string",
        "const char *s = \"no close\nint b; /* real comment */\n",
    ),
    (
        "escape at end of string",
        "const char *s = \"ends with backslash \\\\\";\nint c;\n",
    ),
    ("escape as last char of file", "const char *s = \"\\"),
    ("star at last char", "int d; /*"),
    ("slash at last char", "int e; /"),
    ("crlf line comment", "int f; // comment\r\nint g;\r\n"),
    (
        "unicode in comment",
        "int h; /* café résumé — dash */\nint i;\n",
    ),
    (
        "astral chars in comment",
        "int j; /* 🚀🎉 emoji */\nint k;\n",
    ),
    (
        "unicode in string",
        "const char *s = \"café 🚀\";\nint l;\n",
    ),
    ("nested-looking block", "/* outer /* inner */ int m;\n"),
    ("comment right after string", "\"str\"/*c*/int n;\n"),
    (
        "backtick template",
        "const t = `multi\nline ${x} // not comment`;\nint o;\n",
    ),
    (
        "single quotes with escapes",
        "char c = '\\''; // char literal\nint p;\n",
    ),
    ("empty input", ""),
    ("only a newline", "\n"),
    ("only a comment", "/*x*/"),
];

#[test]
fn fixtures_match_the_oracle_in_c_and_js_modes() {
    for (name, src) in FIXTURES {
        assert_eq!(
            strip_comments_for_regex(src, CommentLang::C),
            oracle(src, false),
            "c: {name}"
        );
        assert_eq!(
            strip_comments_for_regex(src, CommentLang::JavaScript),
            oracle(src, true),
            "js: {name}"
        );
    }
}

/// A tiny deterministic generator, so the corpus reproduces.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, max: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 % max as u64) as usize
    }
}

#[test]
fn a_seeded_corpus_matches_the_oracle() {
    const ATOMS: [&str; 16] = [
        "/*", "*/", "//", "\n", "\"", "'", "`", "\\", "x", " ", "/", "*", "é", "🚀", "\r\n",
        "int a;",
    ];
    let mut rng = Lcg(0x2f);
    for case in 0..500 {
        let len = rng.below(40);
        let s: String = (0..len).map(|_| ATOMS[rng.below(ATOMS.len())]).collect();
        assert_eq!(
            strip_comments_for_regex(&s, CommentLang::C),
            oracle(&s, false),
            "c case {case}: {s:?}"
        );
        assert_eq!(
            strip_comments_for_regex(&s, CommentLang::JavaScript),
            oracle(&s, true),
            "js case {case}: {s:?}"
        );
    }
}
