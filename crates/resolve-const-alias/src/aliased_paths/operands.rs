use super::*;

/// What an initializer does at its own top level (the fork's `TopLevel`, :70-75).
pub(super) enum TopLevel<'a> {
    /// The arms of a conditional, or the operands of a `??` / `||` chain.
    Operands(Vec<&'a str>),
    /// Where an `as` or `satisfies` cast starts.
    Cast(usize),
    /// Neither.
    Plain,
}

/// The fork's sticky `CAST_AT` (`/\s+(?:as|satisfies)\s/y`, :50) tested at `i`: whitespace, the word, whitespace.
fn cast_at(code: &str, i: usize) -> bool {
    let word = skip_js_space(code, i);
    word > i
        && ["as", "satisfies"].iter().any(|w| {
            code[word..]
                .strip_prefix(w)
                .and_then(|rest| rest.chars().next())
                .is_some_and(is_js_space)
        })
}

/// The fork's `MOCK_TYPE` (`/\bMock/`, :53): `Mock` with no ASCII word character before it.
pub(super) fn names_a_mock(text: &str) -> bool {
    text.match_indices("Mock").any(|(at, _)| {
        !text.as_bytes()[..at]
            .last()
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
    })
}

/// A `??` or `||` at `i` outside a conditional closes the operand before it (fork :99-104, :111-116).
fn split_operand<'a>(code: &'a str, i: usize, question: Option<usize>, operands: &mut Vec<&'a str>, start: &mut usize) {
    if question.is_none() {
        operands.push(&code[*start..i]);
        *start = i + 2;
    }
}

/// The conditional `read_top_level` is inside: where its `?` is, and how many conditionals its arms open.
#[derive(Default)]
struct Conditional {
    question: Option<usize>,
    nested: usize,
}

/// A `?` or `:` at `i` that is not part of a `??` (fork :105-110): a `?` opens the conditional or one nested in its
/// arms, a `:` closes a nested one, and the outer conditional's `:` gives its two arms. `?.` is optional chaining
/// unless a digit follows (`a?.5:b` is a conditional), fork :105.
fn conditional_step<'a>(code: &'a str, i: usize, cond: &mut Conditional) -> Option<TopLevel<'a>> {
    let b = code.as_bytes();
    let chains = b.get(i + 1) == Some(&b'.') && !b.get(i + 2).is_some_and(u8::is_ascii_digit);
    match (b[i], cond.question) {
        (b'?', _) if chains => {}
        (b'?', None) => cond.question = Some(i),
        (b'?', Some(_)) => cond.nested += 1,
        (b':', Some(q)) if cond.nested == 0 => return Some(TopLevel::Operands(vec![&code[q + 1..i], &code[i + 1..]])),
        (b':', Some(_)) => cond.nested -= 1,
        _ => {}
    }
    None
}

/// `code` read past its strings and brackets (fork :82-127). `None` when it can't be read that way, or is an arrow
/// function. The loop steps past a skipped string or bracket the way the fork's `i++` does.
pub(super) fn read_top_level(code: &str) -> Option<TopLevel<'_>> {
    let b = code.as_bytes();
    let mut operands = Vec::new();
    let mut cond = Conditional::default();
    let mut start = 0;
    let mut cast = None;
    let mut i = 0;
    while i < b.len() && cast.is_none() {
        let next = b.get(i + 1).copied();
        match (b[i], cond.question) {
            (b'"' | b'\'' | b'`', _) => i = skip_string(code, i)?,
            (b'(' | b'[' | b'{', _) => i = match_bracket(code, i)?,
            (b')' | b']' | b'}', _) => return None,
            (b'?' | b'|', question) if next == Some(b[i]) => {
                split_operand(code, i, question, &mut operands, &mut start);
                i += 1;
            }
            (b'?' | b':', _) => {
                if let Some(arms) = conditional_step(code, i, &mut cond) {
                    return Some(arms);
                }
            }
            (b'=', None) if next == Some(b'>') && operands.is_empty() => return None,
            (_, None) if cast_at(code, i) => cast = Some(i),
            _ => {}
        }
        i += 1;
    }
    if cond.question.is_some() {
        return None;
    }
    if operands.is_empty() {
        return Some(cast.map_or(TopLevel::Plain, TopLevel::Cast));
    }
    operands.push(&code[start..]);
    Some(TopLevel::Operands(operands))
}
