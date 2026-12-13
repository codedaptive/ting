//! `match_brackets`: pair the brackets of the blanked Dart code.

use resolve_dart_blocks::Brackets;

/// Pairs `()`, `[]` and `{}` (fork `matchBrackets`, `dart-local-scope.ts:475-506`). A close pairs with the nearest
/// open of its kind; the opens it skips past stay unpaired, and a close with no open of its kind is left unpaired.
pub(crate) fn match_brackets(code: &[u8]) -> Brackets {
    let mut b = Brackets::default();
    let mut stack: Vec<usize> = Vec::new();
    for (i, &ch) in code.iter().enumerate() {
        let want = match ch {
            b'(' | b'[' | b'{' => {
                b.at.push(i);
                b.partner.push(None);
                b.parent.push(stack.last().copied());
                stack.push(b.at.len() - 1);
                continue;
            }
            b')' => b'(',
            b']' => b'[',
            b'}' => b'{',
            _ => continue,
        };
        let s = stack.iter().rposition(|&open| code[b.at[open]] == want);
        b.at.push(i);
        b.partner.push(None);
        let close = b.at.len() - 1;
        let Some(s) = s else {
            b.parent.push(stack.last().copied());
            continue;
        };
        let open = stack[s];
        stack.truncate(s);
        b.partner[open] = Some(close);
        b.partner[close] = Some(open);
        b.parent.push(b.parent[open]);
    }
    b
}
