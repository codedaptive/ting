// codechi:test rit
use super::affected_walk::AffectedWalk;
use super::print_affected::print_affected;
use ::cli_support::ASCII_GLYPHS;
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};
use ::tool_support::completeness::{reason_details, Completeness, ReasonKind};

fn states() -> Vec<LayerState> {
    vec![LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some("abc".to_string()),
        writes: 4,
        completion: IndexCompletion::Complete,
        origin: None,
    }]
}

fn strings(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_string()).collect()
}

/// A read of `tests` (`uncertain` among them), traversed 3, with one `reason` (`None`: complete) and `stale`.
fn read(
    tests: &[&str],
    uncertain: &[&str],
    reason: Option<(ReasonKind, usize, &str)>,
    stale: &[&str],
) -> StateRead<(AffectedWalk, Completeness, Vec<String>)> {
    let walk = AffectedWalk { levels: Default::default(), tests: strings(tests), traversed: 3, uncertain: strings(uncertain), cut_short: false };
    let mut completeness = Completeness::default();
    completeness.add(reason.and_then(|(kind, count, name)| reason_details(kind, count, &[name])));
    StateRead::Read { value: (walk, completeness, strings(stale)), states: states() }
}

const OPENING: &str = "Tests reached through the code graph, not tests shown to cover the change.\n";
const INDEX: &str = "Index: abc write 4\n";
const UNSETTLED: &str = "May be missing edges: cut short by the index changing during all 3 reads\n\
    Index: abc write 4\n";

const JSON_UNCERTAIN_STALE: &str = r#"{
  "changedFiles": [
    "src/a.ts"
  ],
  "affectedTests": [
    "test/a.ts",
    "test/b.ts"
  ],
  "uncertainTests": [
    "test/b.ts"
  ],
  "totalDependentsTraversed": 3,
  "basis": "graph-reachability",
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "stale",
        "detail": "1 file differs on disk from the index: src/a.ts"
      }
    ]
  },
  "indexState": [
    {
      "folder": "/repo",
      "revision": "abc",
      "writes": 4
    }
  ],
  "staleFiles": [
    "src/a.ts"
  ]
}
"#;

const JSON_PLAIN: &str = r#"{
  "changedFiles": [
    "src/a.ts"
  ],
  "affectedTests": [
    "test/a.ts"
  ],
  "totalDependentsTraversed": 3,
  "basis": "graph-reachability",
  "completeness": {
    "complete": true,
    "reasons": []
  },
  "indexState": [
    {
      "folder": "/repo",
      "revision": "abc",
      "writes": 4
    }
  ]
}
"#;

const JSON_UNSETTLED: &str = r#"{
  "basis": "graph-reachability",
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "cut-short",
        "detail": "cut short by the index changing during all 3 reads"
      }
    ]
  },
  "indexState": [
    {
      "folder": "/repo",
      "revision": "abc",
      "writes": 4
    }
  ]
}
"#;

#[test]
fn zut_print_affected() {
    let both = ["a.test", "z.test"];
    let unsettled = StateRead::Unsettled { states: states() };
    let mut unfinished_states = states();
    unfinished_states[0].completion = IndexCompletion::Incomplete;
    let info = ASCII_GLYPHS.info;
    let stale = Some((ReasonKind::Stale, 1, "src/a.ts"));
    let mark = "Reached only through uncertain edges: ";
    let stale_line = "May be missing edges: 1 file differs on disk from the index: src/a.ts";
    let rows: Vec<(&str, StateRead<_>, usize, bool, bool, String, String)> = vec![
        ("text: opening line, listing with the uncertain mark, end lines",
            read(&both, &["a.test"], None, &[]), 0, false, false,
            format!("{OPENING}\nAffected test files (2):\n\n  a.test [reached only through \
                uncertain edges]\n  z.test\n\nComplete.\n{INDEX}"), String::new()),
        ("text: no tests, cut short, a stale file",
            read(&[], &[], Some((ReasonKind::CutShort, 0, "depth 2")), &["src/a.ts"]), 0, false, false,
            format!("{OPENING}{info} No test files reached through the code graph from the changed files.\n\n\
                May be missing edges: cut short by depth 2\nStale: src/a.ts\n{INDEX}"),
            String::new()),
        ("quiet: paths on stdout; mark, completeness, Stale and Index lines on stderr",
            read(&both, &["z.test"], stale, &["src/a.ts"]), 0, false, true, "a.test\nz.test\n".into(),
            format!("{mark}z.test\n{stale_line}\nStale: src/a.ts\n{INDEX}")),
        ("quiet with nothing marked or stale", read(&["a.test"], &[], None, &[]), 0, false, true,
            "a.test\n".into(), format!("Complete.\n{INDEX}")),
        ("json with an uncertain test and a stale file wins over quiet",
            read(&["test/a.ts", "test/b.ts"], &["test/b.ts"], stale, &["src/a.ts"]), 0, true, true,
            JSON_UNCERTAIN_STALE.into(), String::new()),
        ("json leaves uncertainTests and staleFiles out when none",
            read(&["test/a.ts"], &[], None, &[]), 0, true, false, JSON_PLAIN.into(), String::new()),
        ("unsettled text", unsettled.clone(), 0, false, false, UNSETTLED.into(), String::new()),
        ("unsettled json", unsettled.clone(), 0, true, false, JSON_UNSETTLED.into(), String::new()),
        ("unsettled quiet: nothing on stdout, its lines on stderr", unsettled, 0, false, true,
            String::new(), UNSETTLED.into()),
        ("unsettled text from an unfinished index adds incomplete-index",
            StateRead::Unsettled { states: unfinished_states.clone() }, 0, false, false,
            "May be missing edges: cut short by the index changing during all 3 reads; \
                the index's last build or sync did not finish in /repo, and a sync is finishing it\nIndex: abc write 4\n".into(),
            String::new()),
        ("unsettled text with waiting references",
            StateRead::Unsettled { states: unfinished_states }, 166_980, false, false,
            "May be missing edges: cut short by the index changing during all 3 reads; \
                the index's last build or sync did not finish in /repo, and a sync is finishing it: \
                166,980 references wait for resolution\nIndex: abc write 4\n".into(),
            String::new()),
    ];
    for (row, read, waiting, json, quiet, expected_out, expected_err) in rows {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let changed = strings(&["src/a.ts"]);
        print_affected(&changed, &read, waiting, json, quiet, &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        let printed = (String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!(printed, (expected_out, expected_err), "{row}");
    }
}
