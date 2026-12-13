//! Done 11's requirements the answers cannot show, left to a reviewer reading the code.
use super::{XiuOutcome, XiuOwner, XiuVerdict};

/// The by-review rows, in spec order with the naming note last, each with why no answer can decide it.
const ITEMS: [(&str, &str, &str); 9] = [
    ("A3-same-parser", ":17", "the parser identity is not visible from outside"),
    ("A4-watcher", ":18", "\"same as its watcher\" compares two code paths, not an answer"),
    (
        "B1-test-name-unverified",
        ":24-25",
        "the fixture holds no test-name or name-only place, so those kinds and verified:false are not exercised",
    ),
    (
        "B2-from-outside",
        ":29",
        "from_outside: true needs a caller outside the working folder or a workspace boundary the fixture cannot hold",
    ),
    (
        "B3-sets",
        ":31",
        "only a one-id set is sent; larger sets and --cascade repetition are not exercised",
    ),
    (
        "C-python",
        ":33, :35",
        "the fixture holds Rust only; Python module paths, imports and inline checks are not exercised",
    ),
    (
        "C3-side-effects",
        ":39",
        "whether an argument has side effects is judged on the code; call sites and their side effects come with \
         inlinable:false, which the fixture's single-expression function does not give",
    ),
    ("N-no-record", ":44", "the absence of a record of Xiu's calls is not observable from answers"),
    (
        "N-names",
        ":5",
        "note: Xiu's MCP tools carry no prefix and `-` becomes `_` (server spec rules 0 and 57); the check accepts that \
         spelling only",
    ),
];

/// One `by review` verdict per item, owned by nobody.
pub fn review_items() -> Vec<XiuVerdict> {
    ITEMS
        .iter()
        .map(|&(id, spec_line, answer)| XiuVerdict {
            id: id.to_string(),
            spec_line,
            outcome: XiuOutcome::ByReview,
            answer: answer.to_string(),
            owner: XiuOwner::Nobody,
        })
        .collect()
}
