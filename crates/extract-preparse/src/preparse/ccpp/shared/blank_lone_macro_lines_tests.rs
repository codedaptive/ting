// codechi:test zit
use super::blank_lone_macro_lines;
use super::LoneMacroRules;

fn run(s: &str) -> String {
    run_with(s, &LoneMacroRules::C)
}

fn run_with(s: &str, rules: &LoneMacroRules) -> String {
    String::from_utf16_lossy(&blank_lone_macro_lines(&s.encode_utf16().collect::<Vec<u16>>(), rules))
}

fn sp(n: usize) -> String {
    " ".repeat(n)
}

#[test]
fn blanks_a_macro_alone_on_its_line_before_a_declaration() {
    assert_eq!(run("FMT_BEGIN_NAMESPACE\nclass A {};\n"), format!("{}\nclass A {{}};\n", sp(19)));
    assert_eq!(run("#include <glib.h>\nG_BEGIN_DECLS\r\nint f();"), format!("#include <glib.h>\n{}\r\nint f();", sp(13)));
    // A trailing comment is allowed, but the fork's quick test only passes a file with a bare macro line somewhere.
    assert_eq!(run("  Q_OBJECT // marker\n};"), "  Q_OBJECT // marker\n};");
    assert_eq!(run("FOO_BAR\nint a;\n  Q_OBJECT // marker\n};"), format!("{}\nint a;\n{}// marker\n}};", sp(7), sp(11)));
    let fmt = "FMT_BEGIN_EXPORT\n// A context\n/* more */\ntemplate <class T> class C;";
    assert_eq!(run(fmt), fmt.replace("FMT_BEGIN_EXPORT", &sp(16)));
    // At the end of the file.
    assert_eq!(run("int x;\nFMT_END_EXPORT"), format!("int x;\n{}", sp(14)));
}

#[test]
fn macro_lines_in_a_row_are_each_judged() {
    assert_eq!(run("x = 1 +\nFOO_A\nFOO_B\nint y;"), format!("x = 1 +\nFOO_A\n{}\nint y;", sp(5)));
    assert_eq!(run("int z;\nFOO_A\nFOO_B\nint y;"), format!("int z;\n{}\n{}\nint y;", sp(5), sp(5)));
}

#[test]
fn leaves_operands_short_or_plain_words_and_expression_continuations() {
    for src in [
        "int x =\n  SOME_CONST\n  | OTHER;",
        "NDEBUG\nint x;",
        "AB_\nint x;",
        "FOO_BAR\n+ 1;",
        "FOO_BAR baz\nint x;",
        "f(a,\n  ARG_ONE\n);",
    ] {
        assert_eq!(run(src), src);
    }
    // A template head above continues nothing.
    let head = "template<typename T, typename... A>\nFOO_API\nvoid f();";
    assert_eq!(run(head), head.replace("FOO_API", &sp(7)));
}

// c-cpp.ts OBJC_LONE_MACROS: the code after the macro may start with `@`, which C's rules refuse.
#[test]
fn zut_objc_rules_blank_a_macro_above_a_directive() {
    let src = "NS_ASSUME_NONNULL_BEGIN\n@interface A\n@end\n";
    assert_eq!(run_with(src, &LoneMacroRules::OBJC), format!("{}\n@interface A\n@end\n", sp(23)));
    assert_eq!(run_with(src, &LoneMacroRules::C), src);
}

// c-cpp.ts:1495: a macro that is a body's only statement stays under Objective-C's rules, not under C's.
#[test]
fn zut_objc_rules_keep_a_bodys_sole_statement() {
    let src = "- (void)clear\n{\n\tOF_UNRECOGNIZED_SELECTOR\n}\n";
    assert_eq!(run_with(src, &LoneMacroRules::OBJC), src);
    assert_eq!(run_with(src, &LoneMacroRules::C), format!("- (void)clear\n{{\n\t{}\n}}\n", sp(24)));
    // Only between `{` and `}`: a macro below other code before the `}` is blanked.
    let after_code = "{\n\tx();\n\tOF_SINGLETON_METHODS\n}\n";
    assert_eq!(run_with(after_code, &LoneMacroRules::OBJC), format!("{{\n\tx();\n\t{}\n}}\n", sp(20)));
}
