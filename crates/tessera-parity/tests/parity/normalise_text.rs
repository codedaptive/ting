//! The one normaliser: what a raw answer becomes before it is a golden (crates/tessera-parity/tests/parity/README.md, "What is
//! normalised"). Every rule replaces a value that changes from run to run, or machine to machine, with a fixed
//! token, and each literal pair maps a spelling to its token (a literal starting `\<` only at a word start; one
//! starting `\R` is a regex whose matches become the token; one starting `\X` is a regex whose token's `${n}` takes
//! its nth group, the form output_text_strips uses); nothing else is touched. Line order is never changed: order
//! is part of an answer.
use std::sync::OnceLock;

use regex::{NoExpand, Regex};

/// The regex rules, in the order they run, each with its replacement. Built once per process.
fn rules() -> &'static [(Regex, &'static str)] {
    static RULES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    RULES.get_or_init(|| {
        [
            // ISO-8601 timestamps (log lines, JSON fields).
            (r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?", "<TIME>"),
            // JSON numbers whose key names a duration, a size in bytes, a pid or a moment.
            (r#""(\w*(?:Ms|Millis|Seconds|Bytes|Pid|pid|At))"\s*:\s*-?\d+(?:\.\d+)?"#, "\"$1\":<N>"),
            // Durations in prose, only after a time word, so a number in quoted source ("500ms") stays. A compound
            // duration ("1m 1s") is one duration.
            (
                r"\b(in|took|waited|after)\s+\d+(?:\.\d+)?\s?(?:ms|s|m|min|h)\b(?:\s+\d+(?:\.\d+)?\s?(?:ms|s|m)\b)*",
                "$1 <DUR>",
            ),
            // The database file size in `status`, CLI ("DB Size:") and MCP ("**Database size:**"): it moves with the
            // WAL and page reuse.
            (r"((?:DB Size|Database size):\**\s+)\d[\d.,]*\s*[KMGT]?B\b", "${1}<SIZE>"),
            // Pids in prose: "pid 81234", "PID=77".
            (r"\b(pid|PID|Pid)([ =:]\s*)\d+", "${1}${2}<PID>"),
            // Temp dirs the run did not name itself, from the start of a path to the next blank, quote or comma.
            (r#"(^|[\s"'(=:])(?:/private)?/var/folders/[^\s"',)]+"#, "${1}<TMP>"),
            (r#"(^|[\s"'(=:])/tmp/[^\s"',)]+"#, "${1}<TMP>"),
        ]
        .into_iter()
        .map(|(re, to)| (Regex::new(re).expect("normaliser rule"), to))
        .collect()
    })
}

fn ansi() -> &'static Regex {
    static ANSI: OnceLock<Regex> = OnceLock::new();
    ANSI.get_or_init(|| Regex::new(r"\x1b\[[0-9;]*[A-Za-z]").expect("ansi rule"))
}

/// `text` normalised. First ANSI codes and carriage returns go. Then `literals`, `(literal, token)` pairs in the
/// order given (read_substitutions gives the run's paths longest first; side_substitutions appends the
/// known-differences mappings), replace the run's own paths and spellings, before any rule, so a run folder under a
/// temp dir reads as its token. A literal starting `\<` is a word-start literal: the rest of it is replaced only
/// where it starts the text or follows a blank, backtick, quote or `(` (see `replace_at_word_start`). A literal
/// starting `\R` is a regex: every match of the rest of it is replaced with the token taken literally, so a `$1` in
/// the token stays `$1`. A literal starting `\X` is a regex whose token is expanded, `${n}` being its nth group:
/// output_text_strips uses it, it is not a known-differences row form. Every other literal is a plain substring
/// replace. Then the rules run, trailing blanks on each line go, and the text ends in exactly one newline (an empty
/// text stays empty). Running it on its own output changes nothing.
pub fn normalise_text(text: &str, literals: &[(String, String)]) -> String {
    let mut out = ansi().replace_all(text, "").replace('\r', "");
    for (literal, token) in literals {
        out = if let Some(rest) = literal.strip_prefix("\\<") {
            replace_at_word_start(&out, rest, token)
        } else if let Some(pattern) = literal.strip_prefix("\\R") {
            // read_known_differences refuses a row whose `\R` regex does not compile.
            Regex::new(pattern)
                .expect("a \\R literal is a valid regex")
                .replace_all(&out, NoExpand(token))
                .into_owned()
        } else if let Some(pattern) = literal.strip_prefix("\\X") {
            Regex::new(pattern)
                .expect("a \\X literal is a valid regex")
                .replace_all(&out, token.as_str())
                .into_owned()
        } else {
            out.replace(literal.as_str(), token)
        };
    }
    for (re, to) in rules() {
        out = re.replace_all(&out, *to).into_owned();
    }
    let lines: Vec<&str> = out.split('\n').map(str::trim_end).collect();
    let end = lines
        .iter()
        .rposition(|l| !l.is_empty())
        .map_or(0, |i| i + 1);
    if end == 0 {
        return String::new();
    }
    let mut joined = lines[..end].join("\n");
    joined.push('\n');
    joined
}

/// `text` with each `from` replaced by `to` where `from` starts the text or follows, in `text` as given, a space,
/// tab, newline, backtick, double or single quote or `(`. The boundary is read from the text before this literal's
/// own replacements, so `ts ts sync` maps both words; a `.ts` file name or a word ending in `ts` is left alone.
fn replace_at_word_start(text: &str, from: &str, to: &str) -> String {
    // A bare `\<` names nothing to replace; an empty `from` would match without advancing.
    if from.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut prev: Option<char> = None;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let at_start = matches!(prev, None | Some(' ' | '\t' | '\n' | '`' | '"' | '\'' | '('));
        if at_start && rest.starts_with(from) {
            out.push_str(to);
            prev = from.chars().last();
            rest = &rest[from.len()..];
        } else {
            out.push(c);
            prev = Some(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}
