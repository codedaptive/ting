//! `c_statement_lines`: `c-cpp.ts`'s `cStatementLines` over masked C code (fork 4fdda779).

use ::source_files::js::is_word;
use ::source_files::js::js_trim;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    Delimiter(usize),
    Block,
    OtherBraces,
}

/// Heuristically mark lines whose first code token starts a statement in a function-body-like block. Mask comments,
/// directives and literals first so their delimiters do not affect the stack. An unbraced control body is excluded
/// to avoid detaching an `else` or `while` with an inserted `;`. Empty lines are false; callers also treat indices
/// beyond the vector as false. An unmatched delimiter in a conditional branch can hide lines until a closing brace.
pub(crate) fn c_statement_lines(code: &[u8]) -> Vec<bool> {
    let mut statements = vec![false];
    let mut open = Vec::new();
    let mut line = 0;
    let mut at_line_start = true;
    let mut prev = None;
    let mut after_control_head = false;
    for (i, &ch) in code.iter().enumerate() {
        match ch {
            b'\n' => {
                line += 1;
                statements.push(false);
                at_line_start = true;
                continue;
            }
            b' ' | b'\t' | b'\r' => continue,
            _ => {}
        }
        if at_line_start {
            at_line_start = false;
            statements[line] = open.last() == Some(&Open::Block)
                && !after_control_head
                && c_statement_follows(prev.map(|p| code[p]));
        }
        after_control_head = advance(code, i, prev, &mut open);
        prev = Some(i);
    }
    statements
}

fn c_statement_follows(ch: Option<u8>) -> bool {
    matches!(ch, Some(b';' | b'{' | b'}' | b':' | b')'))
}

fn advance(code: &[u8], i: usize, prev: Option<usize>, open: &mut Vec<Open>) -> bool {
    match code[i] {
        b'(' | b'[' => open.push(Open::Delimiter(i)),
        b')' | b']' => {
            if let Some(Open::Delimiter(at)) = open.last().copied() {
                open.pop();
                // Match the fork's ten-unit lookback, including whitespace before the opener; longer gaps miss the keyword.
                return ends_keyword(
                    js_trim(&code[at.saturating_sub(10)..at]),
                    &[b"if", b"for", b"while", b"switch"],
                );
            }
        }
        b'{' => {
            let previous = prev.map(|p| code[p]);
            let block = previous == Some(b'(')
                || (previous == Some(b')') && open.is_empty())
                || (open.last() == Some(&Open::Block)
                    && (c_statement_follows(previous)
                        || prev.is_some_and(|p| {
                            ends_keyword(&code[p.saturating_sub(4)..=p], &[b"else", b"do"])
                        })));
            open.push(if block {
                Open::Block
            } else {
                Open::OtherBraces
            });
        }
        b'}' => {
            // Discard an unmatched delimiter from a conditional branch, but stop at the first brace.
            while let Some(Open::Delimiter(_)) = open.pop() {}
        }
        _ => {}
    }
    false
}

/// The fork's ASCII word boundary, shared by the control-head and `else|do` suffix checks.
fn ends_keyword(code: &[u8], keywords: &[&[u8]]) -> bool {
    keywords.iter().any(|word| {
        code.strip_suffix(*word)
            .is_some_and(|prefix| prefix.last().is_none_or(|&b| !is_word(b)))
    })
}
