//! `swift_receiver_matcher`: reads a Swift receiver's type off a line that declares it.

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_cache::cached_regex::ALWAYS_COMPILES_UP_TO;
use regex::Regex;
use std::cell::OnceCell;
use std::sync::Arc;
use std::sync::LazyLock;

/// A type's optional type arguments (one level of nesting) and array ranks (fork `TYPE_ARGS`).
const TYPE_ARGS: &str = r"(?:<[^;=(){}<>]*(?:<[^;=(){}<>]*>[^;=(){}<>]*)*>)?\s*(?:\[[\s,]*\]\s*)*";

/// A constructor's argument list closed on the line (two levels of nesting, group 2), or left open at the line's end
/// (fork `SWIFT_UNCHAINED_CALL` without its look-ahead, which `unchained` applies).
const CALL_ARGS: &str = r"(?:(\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))|\([^)]*$)";

/// An ASCII word boundary, so a receiver is not read inside a longer word.
const B: &str = r"(?-u:\b)";

/// The index of the tried pattern in `TAILS`, the one that reads every match until an unchained one.
const TRIED: usize = 1;

/// The name-free tails of the constructed, tried and annotated patterns, in that order, each with its gate: the tail
/// alone, unanchored. A pattern is its receiver part followed by its tail, so a line it matches holds a match of the
/// tail, and a line the gate does not match needs no pattern compiled. A gate that does not compile gates nothing.
static TAILS: LazyLock<[(String, Option<Regex>); 3]> = LazyLock::new(|| {
    let w = r"[A-Za-z0-9_]";
    [
        format!(r"\s*=\s*([A-Z][{w}.]*)\s*{TYPE_ARGS}\("),
        format!(r"\s*=\s*(?:try[!?]\s*|(?:try|await)\s+)+([A-Z][{w}.]*)\s*{TYPE_ARGS}{CALL_ARGS}"),
        format!(r"\s*:\s*([A-Z][{w}.]*)"),
    ]
    .map(|tail| {
        let gate = Regex::new(&tail).ok();
        (tail, gate)
    })
});

/// Whether the closed argument list of a match is followed by a member (`.` or `?.`): then the value is what that
/// member returns, not the constructed type (fork `(?!\s*\??\.)`).
fn chained(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.strip_prefix('?').unwrap_or(rest).starts_with('.')
}

/// The raw types a Swift line declares `receiver` with, one per fork Swift receiver pattern that matches, most specific
/// first:
/// `receiver = Type(…)` (type arguments allowed), `let|var receiver = try|try!|try?|await Type(…)` with no member
/// after the call (`try! Realm().write {…}` is a value of what `write` returns, and a bare assignment through `try`
/// may be followed by more chain on the lines below), and `receiver: Type` (a binding or a parameter). Always `Some`.
/// Each pattern needs the receiver literally, so a line without it declares nothing, and each pattern compiles once,
/// on the first line that holds the receiver and matches the pattern's name-free tail (`TAILS`); for a receiver longer
/// than `ALWAYS_COMPILES_UP_TO`, all three compile on the first line that holds it. One that does not compile (past the
/// regex size limit) leaves every line declaring nothing. Each capture is the written type (`DiskStorage.Backend`), not yet normalized.
pub fn swift_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let receiver = receiver.to_string();
    let patterns: [OnceCell<Option<Arc<Regex>>>; 3] = Default::default();
    let all_compile = OnceCell::new();
    Some(move |line: &str| {
        if !line.contains(receiver.as_str()) {
            return Vec::new();
        }
        let pattern = |i: usize| {
            patterns[i]
                .get_or_init(|| cached_regex(&swift_pattern(i, &receiver)))
                .as_ref()
        };
        // A receiver that may not compile (`ALWAYS_COMPILES_UP_TO`) compiles all three before any line answers.
        if receiver.len() > ALWAYS_COMPILES_UP_TO
            && !*all_compile.get_or_init(|| (0..3).all(|i| pattern(i).is_some()))
        {
            return Vec::new();
        }
        let mut found = Vec::new();
        for (i, (_, gate)) in TAILS.iter().enumerate() {
            if gate.as_ref().is_some_and(|gate| !gate.is_match(line)) {
                continue;
            }
            let Some(pattern) = pattern(i) else {
                return Vec::new();
            };
            found.extend(declared(i, pattern, line));
        }
        found
    })
}

/// The `i`th pattern (`TAILS` order) for `receiver`: the receiver as a word (after `let` or `var` for the tried
/// pattern), then the pattern's tail.
fn swift_pattern(i: usize, receiver: &str) -> String {
    let r = regex::escape(receiver);
    let tail = &TAILS[i].0;
    if i == TRIED {
        format!(r"{B}(?:let|var)\s+{r}{B}{tail}")
    } else {
        format!("{B}{r}{B}{tail}")
    }
}

/// The type the `i`th pattern reads off `line`: the first match, or for the tried pattern the first match with no
/// member after its closed argument list.
fn declared(i: usize, pattern: &Regex, line: &str) -> Option<String> {
    let c = if i == TRIED {
        pattern.captures_iter(line).find(|c| {
            c.get(2)
                .is_none_or(|args| !chained(&line[args.end()..]))
        })
    } else {
        pattern.captures(line)
    }?;
    Some(c[1].to_string())
}
