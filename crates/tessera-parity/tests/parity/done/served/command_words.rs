//! The command words the product dispatches, read from its help table and its routing sources.
use std::collections::BTreeSet;

/// Every command word in `program_help` (program_help.rs's text) and `routes` (the routing sources' texts).
///
/// From the help text, only the `const COMMANDS` block counts (the OPTIONS block does not): each tuple's term, the
/// string literal right after its `(` (on the same line or the next), gives its first word, and a `|` in it gives
/// each alternative (`daemon|daemons [options]` is `daemon` and `daemons`); descriptions are not terms. From each
/// route, every string literal before `=>` on a line (a match arm, `"a" | "b" =>`) and the literal after each
/// `command == `. Comment lines (`//` first) are skipped in both.
pub fn command_words(program_help: &str, routes: &[&str]) -> BTreeSet<String> {
    let mut words = help_words(&code_lines(program_help));
    for route in routes {
        for line in code_lines(route).lines() {
            words.extend(route_words(line));
        }
    }
    words
}

/// The text without its comment lines.
fn code_lines(text: &str) -> String {
    text.lines().filter(|line| !line.trim_start().starts_with("//")).map(|line| format!("{line}\n")).collect()
}

/// The words of the terms in the `const COMMANDS` block: from its `= [` to the first `];` line.
fn help_words(text: &str) -> BTreeSet<String> {
    let block = text
        .split_once("const COMMANDS")
        .and_then(|(_, rest)| rest.split_once("= ["))
        .map_or("", |(_, rest)| rest.split_once("\n];").map_or(rest, |(block, _)| block));
    let mut words = BTreeSet::new();
    let mut opened = false;
    for piece in pieces(block) {
        match piece {
            Piece::Literal(term) if opened => {
                let first = term.split_whitespace().next().unwrap_or_default();
                words.extend(first.split('|').filter(|word| !word.is_empty()).map(str::to_string));
                opened = false;
            }
            Piece::Mark('(') => opened = true,
            _ => opened = false,
        }
    }
    words
}

/// The literals before `=>` on `line`, and the literal after each `command == `.
fn route_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let line_pieces = pieces(line);
    let arrow = line_pieces.windows(2).position(|pair| matches!(pair, [Piece::Mark('='), Piece::Mark('>')]));
    if let Some(arrow) = arrow {
        words.extend(line_pieces[..arrow].iter().filter_map(|piece| match piece {
            Piece::Literal(word) => Some(word.clone()),
            Piece::Mark(_) => None,
        }));
    }
    for (at, _) in line.match_indices("command == \"") {
        if let Some(Piece::Literal(word)) = pieces(&line[at + "command == ".len()..]).into_iter().next() {
            words.push(word);
        }
    }
    words
}

/// A string literal's content, or one character of code outside literals.
enum Piece {
    Literal(String),
    Mark(char),
}

/// `text` as literals and non-space characters, in order. A backslash escape inside a literal is kept as written.
fn pieces(text: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut literal = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => literal.extend(['\\'].into_iter().chain(chars.next())),
                        c => literal.push(c),
                    }
                }
                out.push(Piece::Literal(literal));
            }
            c if c.is_whitespace() => {}
            c => out.push(Piece::Mark(c)),
        }
    }
    out
}
