//! `JsBlockIndex`: a text's `{…}` blocks, for finding the innermost one open at an offset (fork
//! name-matcher.ts:15913).

use std::collections::HashMap;

/// A text's `{…}` blocks (fork `JsBlockIndex`, name-matcher.ts:15913-15922). Offsets are bytes into the text read;
/// the text is code with comments and string contents blanked, so every brace in it is code.
pub(crate) struct JsBlockIndex {
    /// The offset each line starts at; the first line's is 0.
    line_starts: Vec<usize>,
    /// The offsets of every `{` and `}`, in order.
    events: Vec<usize>,
    /// The innermost block still open just after each event (its `{` offset), `None` at the top level.
    open: Vec<Option<usize>>,
    /// Each matched `{`'s `}`.
    close: HashMap<usize, usize>,
    /// The text's length.
    length: usize,
}

impl JsBlockIndex {
    /// Reads `code`'s lines and braces (fork `readJsBlocks`, name-matcher.ts:15932-15950). An unmatched `}` closes
    /// nothing; an unmatched `{` closes at the end of the text (see `block_at`).
    pub(crate) fn read(code: &str) -> JsBlockIndex {
        let mut index = JsBlockIndex {
            line_starts: vec![0],
            events: Vec::new(),
            open: Vec::new(),
            close: HashMap::new(),
            length: code.len(),
        };
        let mut stack: Vec<usize> = Vec::new();
        for (i, byte) in code.bytes().enumerate() {
            match byte {
                b'\n' => {
                    index.line_starts.push(i + 1);
                    continue;
                }
                b'{' => stack.push(i),
                b'}' => {
                    if let Some(at) = stack.pop() {
                        index.close.insert(at, i);
                    }
                }
                _ => continue,
            }
            index.events.push(i);
            index.open.push(stack.last().copied());
        }
        index
    }

    /// The offset of a 1-based line and a byte column on it (fork `jsOffset`, name-matcher.ts:15953-15955): a line
    /// past the text's last counts from its end.
    pub(crate) fn offset(&self, line: usize, column: usize) -> usize {
        line.checked_sub(1)
            .and_then(|at| self.line_starts.get(at))
            .copied()
            .unwrap_or(self.length)
            + column
    }

    /// The innermost `{…}` holding an offset as its `{` and `}` offsets, the text's end for a `}` never written;
    /// `None` at the text's top level (fork `jsBlockAt`, name-matcher.ts:15958-15968). A brace at the offset itself
    /// does not count: the `{` of a block lies in the block around it.
    pub(crate) fn block_at(&self, offset: usize) -> Option<(usize, usize)> {
        let before = self.events.partition_point(|&event| event < offset);
        let open = (*self.open.get(before.checked_sub(1)?)?)?;
        Some((open, self.close.get(&open).copied().unwrap_or(self.length)))
    }
}
