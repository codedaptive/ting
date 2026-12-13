use strip_comments_languages::{strip_comments_for_regex, CommentLang::*};

#[test]
fn python_comments_and_literals() {
    let strip = |src| strip_comments_for_regex(src, Python);
    assert_eq!(strip("a = '#x' # y\n"), "a = '#x'    \n");
    assert_eq!(strip("\"\"\"a\nb\"\"\"c"), "    \n    c");
    assert_eq!(strip("'''a'''"), "       ");
    assert_eq!(strip("\"\"\"a\\\"\"\"b\"\"\"c"), "            c");
    assert_eq!(strip("x\n'''abc"), "x\n      ");
}

#[test]
fn ruby_comments_and_literals() {
    let strip = |src| strip_comments_for_regex(src, Ruby);
    assert_eq!(strip("=begin\nx\n  =end\ny"), "      \n \n      \ny");
    assert_eq!(
        strip("=begin\n=end trailing\nz"),
        "      \n             \nz"
    );
    assert_eq!(strip("a =begin\n"), "a =begin\n");
    assert_eq!(strip("x = \"#a\" # b"), "x = \"#a\"    ");
    assert_eq!(strip("=begin\nx"), "      \n ");
}

#[test]
fn rust_comments_and_literals() {
    let strip = |src| strip_comments_for_regex(src, Rust);
    assert_eq!(strip("/* a /* b */ c */ d"), "                  d");
    assert_eq!(strip("x /* a /* b */ c"), "x               ");
    assert_eq!(strip("\"a // b\nc\" // d"), "\"a // b\nc\"     ");
    assert_eq!(strip("'\"' // c"), "'\"'     ");
}

#[test]
fn php_comments_and_literals() {
    let strip = |src| strip_comments_for_regex(src, Php);
    assert_eq!(
        strip("a // b\nc # d\ne /* f */ g"),
        "a     \nc    \ne         g"
    );
    let src = "x('// a', \"# b\", `/* c */`);";
    assert_eq!(strip(src), src);
    assert_eq!(strip("'a\n# b"), "'a\n   ");
}

#[test]
fn go_comments_and_literals() {
    let strip = |src| strip_comments_for_regex(src, Go);
    assert_eq!(
        strip("a // b\n`c // d\ne` /* f */"),
        "a     \n`c // d\ne`        "
    );
    assert_eq!(strip("\"// a\" // b"), "\"// a\"     ");
    assert_eq!(strip("\"a\n// b"), "\"a\n    ");
    assert_eq!(strip("'\"' // c"), "'\"'     ");
    assert_eq!(strip("`abc // d"), "`abc // d");
}

#[test]
fn erlang_comments_and_literals() {
    let strip = |src| strip_comments_for_regex(src, Erlang);
    assert_eq!(
        strip("f('a%b', \"c%d\", $%) % e"),
        "f('a%b', \"c%d\", $%)    "
    );
    assert_eq!(strip("$\\n % c"), "$\\n    ");
    assert_eq!(strip("'a\n% b' % c"), "'a\n% b'    ");
}


#[test]
fn only_javascript_and_typescript_protect_single_quoted_strings_in_c_style_code() {
    let src = "'//x' //y\n/*z*/ok";
    for lang in [JavaScript, TypeScript] {
        assert_eq!(strip_comments_for_regex(src, lang), "'//x'    \n     ok", "{lang:?}");
    }
    for lang in [Java, CSharp, Swift, C, Cpp] {
        assert_eq!(strip_comments_for_regex(src, lang), "'        \n     ok", "{lang:?}");
    }
}

#[test]
fn masked_multibyte_text_keeps_newline_and_match_offsets_in_every_language() {
    for lang in [Python, Ruby, Rust, Php, Go, Erlang, JavaScript, TypeScript, Java, CSharp, Swift, C, Cpp] {
        let prefix = match lang { Python | Ruby => "#", Erlang => "%", _ => "//" };
        let comment = format!("{prefix} café 🚀");
        let src = format!("{comment}\ncall()");
        assert_eq!(strip_comments_for_regex(&src, lang), format!("{}\ncall()", " ".repeat(comment.len())), "{lang:?}");
    }
}
