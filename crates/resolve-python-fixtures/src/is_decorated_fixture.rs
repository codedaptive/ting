//! Whether a Python function's decorator lines make it a pytest fixture.

use std::sync::LazyLock;

use ::regex::Regex;
use shared_model::{Language, Node, NodeKind};

/// Fork `^@(?:\w+\.)*fixture\b` (name-matcher.ts:4786), `\w` and `\b` ASCII as in JavaScript.
static FIXTURE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^@(?:[A-Za-z0-9_]+\.)*fixture(?-u:\b)").ok());

/// How many lines above the `def` line are read for decorators (fork `i >= n.startLine - 16`).
const REACH: usize = 15;

/// Whether the decorator lines above the Python function `n`'s `def` hold `@fixture` or `@pkg.fixture`, with or
/// without arguments (fork `isDecoratedFixture`, name-matcher.ts:4776-4789). Anything but a Python function is not one,
/// and `with_lines` is not called for it. Otherwise `with_lines` is handed the walk and calls it with the lines of
/// `n.file_path` (`&[]` when the file cannot be read), so each caller lends lines from its own store; its answer is
/// returned.
pub(crate) fn is_decorated_fixture(
    n: &Node,
    with_lines: impl FnOnce(&mut dyn FnMut(&[String]) -> bool) -> bool,
) -> bool {
    if n.language != Language::Python || n.kind != NodeKind::Function {
        return false;
    }
    with_lines(&mut |lines| walk(n.start_line, lines))
}

/// The fork's walk (name-matcher.ts:4779-4788): upward from the line above the `def` on line `start_line`, through at
/// most 15 lines. Each line starts with `@`, or sits inside a decorator's parentheses (a decorator whose arguments span
/// lines); the first line that is neither ends the run.
fn walk(start_line: u32, lines: &[String]) -> bool {
    let def = (start_line as usize).saturating_sub(1);
    let mut open = 0i64;
    for i in (def.saturating_sub(REACH)..def).rev() {
        let text = lines.get(i).map_or("", |l| l.trim());
        open += text
            .chars()
            .map(|c| match c {
                ')' => 1,
                '(' => -1,
                _ => 0,
            })
            .sum::<i64>();
        if open > 0 {
            continue;
        }
        if !text.starts_with('@') {
            return false;
        }
        if FIXTURE.as_ref().is_some_and(|re| re.is_match(text)) {
            return true;
        }
    }
    false
}
