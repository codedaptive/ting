//! `read_dart_chain`: a Dart chain read backwards from its last character.

use crate::dart_chain::DartChain;
use crate::dart_chain_head::DartChainHead;
use crate::dart_chain_link::DartChainLink;
use crate::dart_opening::dart_opening;
use resolve_dart_lexer::is_word_char;
use resolve_call_syntax::split_top_level;
use shared_text::is_js_whitespace as is_js_space;

/// How many links and the head the walk reads at most (the fork's 32 steps): a longer chain is not typed.
const MAX_STEPS: usize = 32;
/// How far back a `[` or `(` is looked for, in bytes (the fork's default `dartOpening` limit, 20000 UTF-16 units: the
/// same on ASCII): a call's arguments can be long.
const BRACKET_REACH: usize = 20_000;
/// How far back a type argument list's `<` is looked for, in bytes (the fork's 400 UTF-16 units): one is short.
const TYPE_ARGUMENTS_REACH: usize = 400;
/// How many bytes before a head's name are read for the word written before it (the fork's `j - 10 .. j + 1`).
const KEYWORD_WINDOW: usize = 11;

/// One step of the walk: a link read, or the head that ends the chain.
enum Step {
    Link(DartChainLink),
    Head(DartChainHead),
}

/// The walk's place: `i` is one past the byte it reads next, so 0 is before the text.
struct Back<'a> {
    text: &'a str,
    i: usize,
}

/// The links and head of the Dart expression whose last character is at byte `end` of the blanked code, read
/// backwards (fork `readDartChain`, `name-matcher.ts:5593-5660`): `FutureProvider.autoDispose` is `FutureProvider`
/// then `.autoDispose`; `events.map(mapper)` is `events` then `.map(…)`. A `!` or `?` before a `.` is passed over.
/// `None` for a shape the walk does not read: a cascade section, a number, a call of an expression, an unmatched
/// bracket, or more than `MAX_STEPS` steps.
pub fn read_dart_chain(text: &str, end: usize) -> Option<DartChain> {
    let mut back = Back { text, i: end + 1 };
    let mut links = Vec::new();
    for _ in 0..MAX_STEPS {
        match back.step()? {
            Step::Link(link) => links.push(link),
            Step::Head(head) => {
                links.reverse();
                return Some(DartChain { head, links });
            }
        }
    }
    None
}

impl Back<'_> {
    /// The byte the walk reads next.
    fn cur(&self) -> Option<u8> {
        self.text.as_bytes().get(self.i.checked_sub(1)?).copied()
    }

    /// One link, or the head.
    fn step(&mut self) -> Option<Step> {
        self.i = space_start(self.text, self.i);
        while self.cur() == Some(b'!') {
            self.i -= 1;
            self.i = space_start(self.text, self.i);
        }
        match self.cur() {
            Some(b']') => {
                self.i = dart_opening(self.text, self.i - 1, '[', ']', BRACKET_REACH)?;
                Some(Step::Link(DartChainLink { name: String::new(), type_args: Vec::new(), call: false, index: true }))
            }
            Some(b'\'' | b'"') => Some(Step::Head(DartChainHead::String)),
            Some(b')') => self.called(),
            // `BlocProvider<CounterCubit>.value(…)`: a type written with its arguments.
            Some(b'>') => self.type_arguments().and_then(|type_args| self.named(false, type_args)),
            _ => self.named(false, Vec::new()),
        }
    }

    /// The step ending in the `)` before the walk: a call of a name, or a parenthesized head.
    fn called(&mut self) -> Option<Step> {
        let close = self.i - 1;
        let open = dart_opening(self.text, close, '(', ')', BRACKET_REACH)?;
        self.i = open;
        self.i = space_start(self.text, self.i);
        let type_args = if self.cur() == Some(b'>') { self.type_arguments()? } else { Vec::new() };
        if self.cur().is_some_and(is_word_char) {
            return self.named(true, type_args);
        }
        // `(…)` with no name before it is the head, unless an expression is called: `f()(…)`.
        if !type_args.is_empty() || matches!(self.cur(), Some(b')' | b']')) {
            return None;
        }
        Some(Step::Head(DartChainHead::Paren { open, close }))
    }

    /// The type arguments whose `>` is before the walk, split at their top-level commas; the walk goes on before
    /// their `<`.
    fn type_arguments(&mut self) -> Option<Vec<String>> {
        let gt = self.i - 1;
        let lt = dart_opening(self.text, gt, '<', '>', TYPE_ARGUMENTS_REACH)?;
        self.i = lt;
        self.i = space_start(self.text, self.i);
        Some(split_top_level(&self.text[lt + 1..gt]))
    }

    /// The name before the walk: a link when a `.` (not a cascade's `..`) is written before it, else the head.
    fn named(&mut self, call: bool, type_args: Vec<String>) -> Option<Step> {
        let bytes = self.text.as_bytes();
        let name_end = self.i;
        while self.cur().is_some_and(is_word_char) {
            self.i -= 1;
        }
        let name = self.text.get(self.i..name_end)?.to_owned();
        name.bytes().next().filter(|b| !b.is_ascii_digit())?;
        let j = space_start(self.text, self.i);
        if j == 0 || bytes[j - 1] != b'.' {
            let keyword = keyword_before(&bytes[j.saturating_sub(KEYWORD_WINDOW)..j]);
            return Some(Step::Head(DartChainHead::Name { name, type_args, call, keyword, at: self.i }));
        }
        // `obj..a().b()`: a cascade section's receiver is the cascade's target.
        if j >= 2 && bytes[j - 2] == b'.' {
            return None;
        }
        self.i = j - 1;
        if self.cur() == Some(b'?') {
            self.i -= 1;
        }
        Some(Step::Link(DartChainLink { name, type_args, call, index: false }))
    }
}

/// Where the run of whitespace (the fork's `\s`) ending at byte `i` starts; `i` when there is none.
fn space_start(text: &str, mut i: usize) -> usize {
    while let Some(c) = text.get(..i).and_then(|before| before.chars().next_back()).filter(|&c| is_js_space(c)) {
        i -= c.len_utf8();
    }
    i
}

/// The word `window` ends with (the fork's `/([A-Za-z_]\w*)$/`): its last run of ASCII letters, digits and `_`,
/// from the first letter or `_` in the run; empty for none.
fn keyword_before(window: &[u8]) -> String {
    let run = window.iter().rev().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count();
    let word = &window[window.len() - run..];
    let start = word.iter().position(|b| !b.is_ascii_digit()).unwrap_or(word.len());
    String::from_utf8_lossy(&word[start..]).into_owned()
}
