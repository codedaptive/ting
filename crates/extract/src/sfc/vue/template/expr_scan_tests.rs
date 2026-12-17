// codechi:test zit
use std::collections::HashSet;

use super::{ExprScan, PrevToken};

#[test]
fn starts_empty() {
    let outer = |_: &str| false;
    let scan = ExprScan {
        s: b"a()",
        start: 0,
        end: 3,
        outer: &outer,
        params: HashSet::new(),
        found: Vec::new(),
        parens: Vec::new(),
        last_group: None,
        last_ident: None,
        function_pending: false,
        prev: PrevToken::Start,
    };
    assert!(scan.found.is_empty() && scan.parens.is_empty() && !(scan.outer)("a"));
    assert_eq!((scan.start, scan.end, scan.prev), (0, 3, PrevToken::Start));
}
