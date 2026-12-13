use super::*;

/// The type a type character declares (`Dim aStr$`, `For i% = 0 …`), an array when bounds follow it, at the first
/// match not followed by more of a name (fork `VB_TYPE_CHARS`, vbnet-receivers.ts:80-83).
pub(super) fn type_char(code: &str, p: &VbPatterns) -> Option<VbType> {
    let mut at = 0;
    while let Some(c) = p.type_char.captures_at(code, at) {
        let rest = &code[c.get(0)?.end()..];
        let array = match after_bounds(rest) {
            Some(after) if !name_goes_on(after) => Some(true),
            _ => (!name_goes_on(rest)).then_some(false),
        };
        if let Some(array) = array {
            let name = match c.get(1)?.as_str() {
                "$" => "String",
                "%" => "Integer",
                "&" => "Long",
                "!" => "Single",
                "#" => "Double",
                _ => "Decimal",
            };
            return Some(VbType { name: name.to_string(), array, ..VbType::default() });
        }
        at = next_char(code, c.get(0)?.start());
    }
    None
}

/// What a `For Each` over `collection` binds: the `Of` type of a closing `.OfType(Of T)` or `.Cast(Of T)`, else
/// the elements of a plain variable, else `Unknown`.
pub(super) fn each_binding(collection: &str) -> VbBinding {
    let of_type = ELEMENTS.as_ref().zip(ELEMENTS_TAIL.as_ref()).and_then(|(elements, tail)| {
        let m = elements.find(collection)?;
        tail.is_match(&collection[m.end()..]).then(|| read_vb_type(collection, m.end()))?
    });
    match of_type {
        Some(t) => VbBinding::Type(t),
        None if IDENTIFIER.as_ref().is_some_and(|re| re.is_match(collection)) => {
            VbBinding::Each { collection: collection.to_string() }
        }
        None => VbBinding::Unknown,
    }
}

/// The first match of `re` that `accept` takes, trying each start in turn as a backtracking engine would.
pub(super) fn first_match<'a>(code: &'a str, re: &Regex, accept: impl Fn(&Captures<'a>) -> bool) -> Option<Captures<'a>> {
    let mut at = 0;
    while let Some(c) = re.captures_at(code, at) {
        if accept(&c) {
            return Some(c);
        }
        at = next_char(code, c.get(0)?.start());
    }
    None
}

/// The byte index after the character at `at`, past the end when there is none.
pub(super) fn next_char(code: &str, at: usize) -> usize {
    at + code[at..].chars().next().map_or(1, char::len_utf8)
}

/// Whether the character before byte `at` is an ASCII word character or `.` (the fork's `(?<![\w.])`).
pub(super) fn after_word_or_dot(code: &str, at: usize) -> bool {
    code[..at].chars().next_back().is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.')
}

/// Whether what follows a name only uses it: more of a name, a `.Member`, or `(args)` that are not array bounds
/// (the fork's `declared` lookahead, vbnet-receivers.ts:239).
pub(super) fn used(rest: &str) -> bool {
    if rest.starts_with(|ch: char| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.') {
        return true;
    }
    let t = rest.trim_start();
    t.starts_with('.') || (t.starts_with('(') && after_bounds(t).is_none())
}

/// The text after array bounds (`()`, `(3)`, `(,)`) at the start of `rest`, whitespace before them allowed.
fn after_bounds(rest: &str) -> Option<&str> {
    rest.trim_start()
        .strip_prefix('(')?
        .trim_start_matches(|ch: char| ch.is_whitespace() || ch.is_ascii_digit() || ch == ',')
        .strip_prefix(')')
}

/// Whether more of a name, or another type character, follows (the fork's `(?![\w$%&!#@])`).
fn name_goes_on(rest: &str) -> bool {
    rest.starts_with(|ch: char| ch.is_ascii_alphanumeric() || "_$%&!#@".contains(ch))
}
