//! `objc_head_line`: what a line read while an Objective-C class head is open does to it.

use std::sync::LazyLock;

use regex::Regex;

/// A head going on with its superclass or protocol list (fork name-matcher.ts:8545).
static HEAD_GOES_ON: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*[<:]").ok());
/// A blank, comment or preprocessor line, which does not end a head (fork name-matcher.ts:8552).
static NOT_CODE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*(?:$|/\*|\*|#)").ok());

fn is(pattern: &LazyLock<Option<Regex>>, line: &str) -> bool {
    pattern.as_ref().is_some_and(|re| re.is_match(line))
}

/// A line read while a class head is open (fork name-matcher.ts:8541-8557), `opened` when the head itself is on it
/// (the line is then what follows the head) and `open` the head's unclosed `<` and `(` so far, which this line
/// updates. A class declares ivars only in a block that is the first code after its head; the head may go on with
/// its superclass or protocol list on the next lines (ObjFW's `@interface OFKernelEventObserverTests: OTTestCase`
/// over `    <OFKernelEventObserverDelegate>`). `Some(Some(brace))` when the ivar block opens at byte `brace`;
/// `Some(None)` when other code ends the head; `None` while the head goes on, or on a blank, comment or preprocessor
/// line.
pub(crate) fn objc_head_line(line: &str, opened: bool, open: &mut i64) -> Option<Option<usize>> {
    let in_head = opened || *open > 0 || is(&HEAD_GOES_ON, line);
    *open += line
        .chars()
        .map(|c| match c {
            '<' | '(' => 1,
            '>' | ')' => -1,
            _ => 0,
        })
        .sum::<i64>();
    if let Some(brace) = line.find('{') {
        return Some(Some(brace));
    }
    (!(in_head || *open > 0 || is(&NOT_CODE, line))).then_some(None)
}
