// codechi:test rit
//! Text formatting of cycle groups, including the twelve-file display limit, ending with their completeness, stale
//! and index lines (SPEC-ting-server rules 53 and 56).

use super::print_cycles_text;
use ::cli_support::UNICODE_GLYPHS;
use ::store::{IndexCompletion, LayerId, LayerState};
use ::tool_support::completeness::{Completeness, CompletenessReason, ReasonKind};

fn states() -> Vec<LayerState> {
    vec![LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some("abc".to_string()),
        writes: 4,
        completion: IndexCompletion::Complete,
    }]
}

fn files(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("f{i:02}")).collect()
}

const INDEX: &str = "Index: abc write 4\n";
const UNFINISHED: &str = "May be missing edges: the index's last build or sync did not finish\n";

/// The completeness of an answer from an unfinished index: `incomplete-index` alone (rule 56).
fn unfinished() -> Completeness {
    let detail = "the index's last build or sync did not finish".to_string();
    Completeness {
        reasons: vec![CompletenessReason { kind: ReasonKind::IncompleteIndex, detail }],
        ..Default::default()
    }
}

#[test]
fn zut_print_cycles_text() {
    let one = vec![vec!["src/a.ts".to_string(), "src/b.ts".to_string()]];
    let two = vec![files(2), vec!["c".into(), "d".into(), "e".into()]];
    let twelve = "   f00\n   f01\n   f02\n   f03\n   f04\n   f05\n   f06\n   f07\n   f08\n   f09\n   f10\n   f11\n";
    let unfinished = unfinished();
    let rows: Vec<(&str, Vec<Vec<String>>, Option<&Completeness>, &[&str], String)> = vec![
        ("empty unfinished", vec![], Some(&unfinished), &[], format!("✓ No circular imports found\n\n{UNFINISHED}{INDEX}")),
        ("one group unfinished stale", one.clone(), Some(&unfinished), &["src/a.ts"],
            format!("\nCircular imports: 1 group, 2 files\n\n1. 2 files\n   src/a.ts\n   src/b.ts\n\n{UNFINISHED}Stale: src/a.ts\n{INDEX}")),
        ("empty", vec![], None, &[], format!("✓ No circular imports found\n\n{INDEX}")),
        ("empty stale", vec![], None, &["src/a.ts"], format!("✓ No circular imports found\n\nStale: src/a.ts\n{INDEX}")),
        ("one group", one.clone(), None, &[],
            format!("\nCircular imports: 1 group, 2 files\n\n1. 2 files\n   src/a.ts\n   src/b.ts\n\n{INDEX}")),
        ("one group stale", one, None, &["src/a.ts", "src/b.ts"],
            format!("\nCircular imports: 1 group, 2 files\n\n1. 2 files\n   src/a.ts\n   src/b.ts\n\nStale: src/a.ts\nStale: src/b.ts\n{INDEX}")),
        ("two groups", two, None, &[],
            format!("\nCircular imports: 2 groups, 5 files\n\n1. 2 files\n   f00\n   f01\n\n2. 3 files\n   c\n   d\n   e\n\n{INDEX}")),
        ("fourteen files", vec![files(14)], None, &[],
            format!("\nCircular imports: 1 group, 14 files\n\n1. 14 files\n{twelve}   ... and 2 more (--json lists them all)\n\n{INDEX}")),
        ("twelve files", vec![files(12)], None, &[],
            format!("\nCircular imports: 1 group, 12 files\n\n1. 12 files\n{twelve}\n{INDEX}")),
    ];
    for (name, cycles, completeness, stale, expected) in rows {
        let stale: Vec<String> = stale.iter().map(|path| (*path).to_string()).collect();
        let mut out = Vec::new();
        print_cycles_text(&cycles, completeness, &states(), &stale, &UNICODE_GLYPHS, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{name}");
    }
}
