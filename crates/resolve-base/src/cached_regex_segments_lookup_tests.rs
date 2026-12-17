// codechi:test zit
//! `Segments::lookup`: a probation hit moves the pattern to protected, and the protected pattern
//! that move pushes out returns to probation.

use crate::cached_regex_segments::Segments;
use crate::lru_memo::LruMemo;
use regex::Regex;
use std::sync::Arc;

/// Probation holds 2 and protected 1; `p` and `q` start in probation. Each row is one lookup in
/// order, its answer, and which patterns each segment holds after it.
#[test]
fn a_probation_hit_is_promoted_and_the_pushed_out_pattern_demoted() {
    let mut segments = Segments { probation: LruMemo::new(2), protected: LruMemo::new(1) };
    for pattern in ["p", "q"] {
        segments.probation.insert(pattern, Arc::new(Regex::new(pattern).unwrap()));
    }
    let rows: [(&str, Option<&str>, &[&str], &[&str]); 4] = [
        ("r", None, &[], &["p", "q"]),
        ("p", Some("p"), &["p"], &["q"]),
        ("p", Some("p"), &["p"], &["q"]),
        ("q", Some("q"), &["q"], &["p"]),
    ];
    for (step, (pattern, found, protected, probation)) in rows.into_iter().enumerate() {
        let answer = segments.lookup(pattern);
        assert_eq!(answer.as_deref().map(Regex::as_str), found, "step {step}: answer");
        for key in ["p", "q", "r"] {
            let in_protected = segments.protected.get(key).is_some();
            let in_probation = segments.probation.get(key).is_some();
            assert_eq!(in_protected, protected.contains(&key), "step {step}: {key} protected");
            assert_eq!(in_probation, probation.contains(&key), "step {step}: {key} probation");
        }
    }
}
