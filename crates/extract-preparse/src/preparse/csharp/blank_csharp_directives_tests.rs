// codechi:test zut
use super::blank_csharp_directives;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_csharp_directives(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_conditional_directives_and_keeps_the_guarded_code() {
    let src = "enum ReadType {\n#if HAVE_DATE\n    ReadAsDate,\n#endif\n    ReadAsDouble,\n}\n";
    let want = "enum ReadType {\n             \n    ReadAsDate,\n      \n    ReadAsDouble,\n}\n";
    assert_eq!(run(src), want);
    assert_eq!(run(src).len(), src.len());
}

#[test]
fn keeps_the_indent_blanks_a_carriage_return_and_takes_elif_and_else() {
    // `[^\n]*` takes the `\r`, so it becomes a space too.
    assert_eq!(run("  # elif X\r\n\t#else\r\nx"), format!("  {}\n\t{}\nx", " ".repeat(9), " ".repeat(6)));
    assert_eq!(run("\t#else // c\nx"), format!("\t{}\nx", " ".repeat(10)));
}

#[test]
fn leaves_other_directives_and_longer_words_alone() {
    for src in ["#region Fields\n", "#pragma warning disable\n", "#nullable enable\n", "#ifdef X\n", "#endifs\n", "x # if\n"] {
        assert_eq!(run(src), src);
    }
}
