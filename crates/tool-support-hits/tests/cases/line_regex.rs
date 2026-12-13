use tool_support_hits::{line_regex, GrepError};

const NEWLINE: &str = "the literal \"\\n\" is not allowed in a regex\n\nConsider enabling multiline mode with the --multiline flag (or -U for short).\nWhen multiline mode is enabled, new line characters can be matched.";
const PCRE2: &str =
    "\n\nConsider enabling PCRE2 with the --pcre2 flag, which can handle backreferences\nand look-around.";

#[test]
fn line_regex_matches_and_refuses_as_ripgrep_does() {
    let range = "error: invalid repetition count range, the start must be <= the end";
    let multiline = &NEWLINE[NEWLINE.find("\n\n").unwrap_or(0)..];
    // (pattern, fixed, ignore case, a line and whether it matches, or ripgrep 15.2.0's refusal)
    let rows: Vec<(&str, bool, bool, Result<(&[u8], bool), String>)> = vec![
        ("a.b", true, false, Ok((b"axb", false))),
        ("a.b", true, false, Ok((b"a.b", true))),
        ("a.b", false, false, Ok((b"axb", true))),
        ("A.B", true, true, Ok((b"a.b", true))),
        ("^b$", false, false, Ok((b"b", true))),
        ("[^a]", false, false, Ok((b"a", false))),
        (r"\n", false, false, Err(NEWLINE.into())),
        ("a\nb", true, false, Err(NEWLINE.into())),
        (
            "a{2,1}",
            false,
            false,
            Err(format!("regex parse error:\n    (?:a{{2,1}})\n        ^^^^^\n{range}")),
        ),
        (
            r"\0",
            false,
            false,
            Err(format!(
                "regex parse error:\n    (?:\\0)\n       ^^\nerror: backreferences are not supported{PCRE2}"
            )),
        ),
        (
            "backreferences{2,1}",
            false,
            false,
            Err(format!(
                "regex parse error:\n    (?:backreferences{{2,1}})\n                     ^^^^^\n{range}{PCRE2}"
            )),
        ),
        (
            "the literal not allowed backreferences{2,1}",
            false,
            false,
            Err(format!(
                "regex parse error:\n    (?:the literal not allowed backreferences{{2,1}})\n                                             ^^^^^\n{range}{multiline}{PCRE2}"
            )),
        ),
    ];
    let mut failures = Vec::new();
    for (pattern, fixed, ignore_case, expected) in rows {
        let actual = line_regex(pattern, fixed, ignore_case);
        let agrees = match (&actual, &expected) {
            (Ok(regex), Ok((line, matches))) => regex.is_match(line) == *matches,
            (Err(GrepError::Pattern(message)), Err(refusal)) => message == refusal,
            _ => false,
        };
        if !agrees {
            failures.push(format!("{pattern:?}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_large_unicode_repetition_reports_the_compile_limit() {
    let Err(GrepError::Pattern(message)) = line_regex(r"\w{10000}", false, false) else {
        panic!("expected a regex size refusal");
    };
    assert!(message.contains("size limit of 104857600"), "{message}");
}

#[test]
fn a_literal_line_feed_takes_precedence_over_the_compile_limit() {
    let Err(GrepError::Pattern(message)) = line_regex(r"\w{10000}\n", false, false) else {
        panic!("expected a multiline refusal");
    };
    assert_eq!(message, NEWLINE);
}
