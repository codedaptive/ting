// codechi:test rit
//! JSON formatting of empty and populated cycle reports, ending with their completeness and index state
//! (SPEC-ting-server rules 53 and 56).

use super::print_cycles_json;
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

const STATE: &str = "\"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ]";
const GROUP: &str = "\"cycles\": [\n    [\n      \"src/a.ts\",\n      \"src/b.ts\"\n    ]\n  ]";
const UNFINISHED: &str = "\"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"incomplete-index\",\n        \"detail\": \"the index's last build or sync did not finish\"\n      }\n    ]\n  }";

/// The completeness of an answer from an unfinished index: `incomplete-index` alone (rule 56).
fn unfinished() -> Completeness {
    let detail = "the index's last build or sync did not finish".to_string();
    Completeness {
        reasons: vec![CompletenessReason { kind: ReasonKind::IncompleteIndex, detail }],
        ..Default::default()
    }
}

#[test]
fn zut_print_cycles_json() {
    let one = vec![vec!["src/a.ts".to_string(), "src/b.ts".to_string()]];
    let unfinished = unfinished();
    let rows: Vec<(&str, &[Vec<String>], Option<&Completeness>, &[&str], String)> = vec![
        ("empty unfinished", &[], Some(&unfinished), &[], format!("{{\n  \"count\": 0,\n  \"cycles\": [],\n  {UNFINISHED},\n  {STATE}\n}}\n")),
        ("one group unfinished stale", &one, Some(&unfinished), &["src/a.ts"],
            format!("{{\n  \"count\": 1,\n  {GROUP},\n  {UNFINISHED},\n  {STATE},\n  \"staleFiles\": [\n    \"src/a.ts\"\n  ]\n}}\n")),
        ("empty", &[], None, &[], format!("{{\n  \"count\": 0,\n  \"cycles\": [],\n  {STATE}\n}}\n")),
        ("one group", &one, None, &[], format!("{{\n  \"count\": 1,\n  {GROUP},\n  {STATE}\n}}\n")),
        ("one group stale", &one, None, &["src/a.ts"],
            format!("{{\n  \"count\": 1,\n  {GROUP},\n  {STATE},\n  \"staleFiles\": [\n    \"src/a.ts\"\n  ]\n}}\n")),
    ];
    for (name, cycles, completeness, stale, expected) in rows {
        let stale: Vec<String> = stale.iter().map(|path| (*path).to_string()).collect();
        let mut out = Vec::new();
        print_cycles_json(cycles, completeness, &states(), &stale, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{name}");
    }
}
