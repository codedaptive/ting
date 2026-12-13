use crate::has_newline_literal::has_newline_literal;
use crate::GrepError;
use regex::bytes::{Regex, RegexBuilder};

/// ripgrep's default matcher for one pattern: `(?:<pattern>)`, the pattern escaped when fixed,
/// built with grep-regex's defaults (Unicode on, octal escapes off, `^` and `$` at line ends,
/// a 100 MiB regex and a 1000 MiB DFA size limit). Every refusal is a pattern error worded as
/// ripgrep words it, a pattern with a literal line feed included.
pub fn line_regex(pattern: &str, fixed: bool, ignore_case: bool) -> Result<Regex, GrepError> {
    let source = if fixed { regex::escape(pattern) } else { pattern.to_owned() };
    let built = RegexBuilder::new(&format!("(?:{source})"))
        .case_insensitive(ignore_case)
        .unicode(true)
        .octal(false)
        .multi_line(true)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(1000 * (1 << 20))
        .build();
    // ripgrep checks the parsed pattern for a line feed before it compiles it, so a syntax
    // error comes first and the line feed outranks the size limit.
    let message = match built {
        Err(regex::Error::Syntax(message)) => message,
        _ if has_newline_literal(&source) => r#"the literal "\n" is not allowed in a regex"#.into(),
        Ok(regex) => return Ok(regex),
        Err(regex::Error::CompiledTooBig(limit)) => {
            format!("compiled regex exceeds size limit of {limit}")
        }
        Err(error) => error.to_string(),
    };
    Err(GrepError::Pattern(with_hints(message)))
}

/// ripgrep's suggestions, appended by what the message's text contains (the pattern quoted in a
/// syntax error included), the multiline one first.
fn with_hints(message: String) -> String {
    let message = if message.contains("the literal") && message.contains("not allowed") {
        format!(
            "{message}\n\nConsider enabling multiline mode with the --multiline flag (or -U for \
             short).\nWhen multiline mode is enabled, new line characters can be matched."
        )
    } else {
        message
    };
    if message.contains("backreferences") || message.contains("look-around") {
        format!(
            "{message}\n\nConsider enabling PCRE2 with the --pcre2 flag, which can handle \
             backreferences\nand look-around."
        )
    } else {
        message
    }
}
