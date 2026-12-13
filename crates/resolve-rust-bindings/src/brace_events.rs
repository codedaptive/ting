//! `brace_events`: every brace of blanked Rust text, with the block open after it.

/// The offsets of every `{` and `}` of `code`, and for each the `{` of the innermost block still open after it (`None`
/// at the top level): what `block_at` searches.
pub(crate) fn brace_events(code: &[u8]) -> (Vec<usize>, Vec<Option<usize>>) {
    let mut events = Vec::new();
    let mut open_after = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for (i, &c) in code.iter().enumerate() {
        match c {
            b'{' => stack.push(i),
            b'}' => {
                stack.pop();
            }
            _ => continue,
        }
        events.push(i);
        open_after.push(stack.last().copied());
    }
    (events, open_after)
}
