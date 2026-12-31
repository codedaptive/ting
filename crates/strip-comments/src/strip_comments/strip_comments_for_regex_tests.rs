// codechi:test zit
//! The fork's `strip-comments.test.ts`, and the length and newline guarantees.

use super::{strip_comments_for_regex, CommentLang};

fn strip(src: &str, lang: CommentLang) -> String {
    strip_comments_for_regex(src, lang)
}

#[test]
fn python_strips_line_comments() {
    let out = strip(
        "x = 1  # path('/fake/', View)\nreal = 2",
        CommentLang::Python,
    );
    assert!(!out.contains("/fake/"));
    assert!(out.contains("real = 2"));
}

#[test]
fn python_strips_triple_quoted_docstrings() {
    let out = strip(
        "\"\"\"\npath('/in-docstring/', View)\n\"\"\"\nreal = 1\n",
        CommentLang::Python,
    );
    assert!(!out.contains("in-docstring"));
    assert!(out.contains("real = 1"));
}

#[test]
fn python_keeps_a_hash_inside_a_string() {
    let out = strip("path('#/fragment/', View)\n", CommentLang::Python);
    assert!(out.contains("'#/fragment/'"));
}

#[test]
fn python_strips_triple_single_quoted_docstrings() {
    let out = strip("'''\npath('/fake/')\n'''\nreal = 1\n", CommentLang::Python);
    assert!(!out.contains("fake"));
    assert!(out.contains("real = 1"));
}

#[test]
fn typescript_strips_line_and_block_comments() {
    let src = "// app.get('/fake', x)\n/* app.get('/also-fake', y) */\napp.get('/real', z)";
    let out = strip(src, CommentLang::TypeScript);
    assert!(!out.contains("fake"));
    assert!(out.contains("'/real'"));
}

#[test]
fn typescript_keeps_slashes_inside_strings() {
    let out = strip(
        "const url = \"https://example.com/path\";\n",
        CommentLang::TypeScript,
    );
    assert!(out.contains("https://example.com/path"));
}

#[test]
fn php_strips_slash_hash_and_block_comments() {
    let src = "// Route::get('/a', X::class)\n# Route::get('/b', Y::class)\n/* Route::get('/c', Z::class) */\nReal::go();";
    let out = strip(src, CommentLang::Php);
    for fake in ["'/a'", "'/b'", "'/c'"] {
        assert!(!out.contains(fake), "{fake}");
    }
    assert!(out.contains("Real::go();"));
}

#[test]
fn ruby_strips_begin_end_blocks() {
    let out = strip(
        "=begin\nget '/fake', to: 'x#y'\n=end\nget '/real', to: 'a#b'\n",
        CommentLang::Ruby,
    );
    assert!(!out.contains("fake"));
    assert!(out.contains("'/real'"));
}

#[test]
fn ruby_strips_hash_comments() {
    let out = strip(
        "# get '/fake', to: 'x#y'\nget '/real', to: 'a#b'\n",
        CommentLang::Ruby,
    );
    assert!(!out.contains("fake"));
    assert!(out.contains("'/real'"));
}

#[test]
fn ruby_begin_needs_a_line_start() {
    let out = strip("x = 1 =begin\ny\n", CommentLang::Ruby);
    assert!(out.contains("=begin"));
}

#[test]
fn ruby_unclosed_begin_runs_to_the_end() {
    let out = strip("a\n=begin\nb\nc", CommentLang::Ruby);
    assert_eq!(out, "a\n      \n \n ");
}

#[test]
fn rust_handles_nested_block_comments() {
    let out = strip(
        "/* outer /* inner */ still in outer */ .route(\"/real\", get(h))",
        CommentLang::Rust,
    );
    assert!(!out.contains("inner"));
    assert!(out.contains("/real"));
}

#[test]
fn go_keeps_raw_strings_and_strips_line_comments() {
    let out = strip(
        "// r.GET(\"/fake\", h)\nr.GET(`/real`, h2)\n",
        CommentLang::Go,
    );
    assert!(!out.contains("fake"));
    assert!(out.contains("`/real`"));
}

#[test]
fn go_raw_strings_span_lines_and_hide_markers() {
    let out = strip("x := `a // b\nc /* d`\n// gone\n", CommentLang::Go);
    assert!(out.contains("`a // b\nc /* d`"));
    assert!(!out.contains("gone"));
}

#[test]
fn go_strips_block_comments() {
    let out = strip(
        "/* r.GET(\"/fake\", h) */\nr.GET(\"/real\", h2)\n",
        CommentLang::Go,
    );
    assert!(!out.contains("fake"));
    assert!(out.contains("\"/real\""));
}

#[test]
fn java_strips_line_and_block_comments() {
    let out = strip(
        "// @GetMapping(\"/fake\")\n/* @PostMapping(\"/also-fake\") */\n@GetMapping(\"/real\")\n",
        CommentLang::Java,
    );
    assert!(!out.contains("fake"));
    assert!(out.contains("\"/real\""));
}

#[test]
fn csharp_strips_line_and_block_comments() {
    let out = strip(
        "// [HttpGet(\"/fake\")]\n/* [HttpPost(\"/also-fake\")] */\n[HttpGet(\"/real\")]\n",
        CommentLang::CSharp,
    );
    assert!(!out.contains("fake"));
    assert!(out.contains("\"/real\""));
}

#[test]
fn swift_strips_line_and_block_comments() {
    let src = "// app.get(\"fake\", use: x)\n/* app.get(\"also-fake\", use: y) */\napp.get(\"real\", use: z)\n";
    let out = strip(src, CommentLang::Swift);
    assert!(!out.contains("fake"));
    assert!(out.contains("\"real\""));
}

#[test]
fn erlang_strips_percent_comments_but_not_atoms_strings_or_chars() {
    let src = "-behaviour('my%atom'). % gone\nX = \"a%b\", C = $%, % gone too\n";
    let out = strip(src, CommentLang::Erlang);
    assert!(out.contains("'my%atom'") && out.contains("\"a%b\"") && out.contains("$%"));
    assert!(!out.contains("gone"));
}

#[test]
fn single_quotes_are_strings_in_javascript_but_not_in_c() {
    let src = "x = 'it'; // c1\ny = '\"'; // c2\n";
    assert!(!strip(src, CommentLang::JavaScript).contains("c1"));
    // In C mode a `'` is no quote: the `"` after it opens a string that runs to the line's end, hiding `c2`.
    assert!(strip(src, CommentLang::C).contains("c2"));
}

#[test]
fn preserves_line_numbers() {
    let out = strip(
        "line1\n# comment with path('/fake/')\nline3",
        CommentLang::Python,
    );
    let lines: Vec<&str> = out.split('\n').collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2], "line3");
}

#[test]
fn preserves_length_in_bytes_for_every_language() {
    let src = "x = 1  # café 🚀 /* path('/fake/') */ // %\n/* é */ \"ü\" `ß`\n";
    for lang in [
        CommentLang::Python,
        CommentLang::JavaScript,
        CommentLang::TypeScript,
        CommentLang::Php,
        CommentLang::Ruby,
        CommentLang::Java,
        CommentLang::CSharp,
        CommentLang::Swift,
        CommentLang::Go,
        CommentLang::Rust,
        CommentLang::C,
        CommentLang::Cpp,
        CommentLang::Erlang,
    ] {
        assert_eq!(strip(src, lang).len(), src.len(), "{lang:?}");
    }
}

#[test]
fn a_blanked_multibyte_comment_keeps_its_bytes() {
    let out = strip("a /* é🚀 */ b", CommentLang::C);
    // `/* ` and ` */` are 6 bytes, é 2 and 🚀 4.
    assert_eq!(out, format!("a {} b", " ".repeat(12)));
    assert_eq!(out.len(), "a /* é🚀 */ b".len());
}
