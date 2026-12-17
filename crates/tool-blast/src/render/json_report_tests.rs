// codechi:test rit
use super::json_report;
use crate::blast::{Area, AreaTests, OutsideFocus, Seed};
use crate::test_support::{changed, hit, module, node, report};
use tool_support::queries_shared::{ChangeStatus, Hunk, HunkLine, HunkShape, LineRange};

/// The fork's object order (render.ts:58-66 over blast.ts:61-141, diff.ts:35-67): every key a full report can
/// carry, optional ones included, written out by hand.
const FULL: &str = r#"{
  "basis": "main",
  "depth": 2,
  "changed": [
    {
      "path": "src/new.rs",
      "status": "renamed",
      "oldPath": "src/old.rs",
      "ranges": [
        {
          "start": 4,
          "end": 4,
          "deletion": true
        },
        {
          "start": 7,
          "end": 8
        }
      ],
      "hunks": [
        {
          "start": 4,
          "end": 4,
          "deletion": true,
          "lines": [
            {
              "n": null,
              "sign": "-"
            }
          ],
          "dropped": 0
        },
        {
          "start": 7,
          "end": 8,
          "lines": [
            {
              "n": 7,
              "sign": "+"
            }
          ],
          "dropped": 1
        }
      ]
    }
  ],
  "unindexed": [
    "new.xyz"
  ],
  "deleted": [
    "gone.rs"
  ],
  "seeds": [
    {
      "id": "fn1",
      "name": "fn1",
      "kind": "function",
      "path": "src/new.rs",
      "span": "L1-L9",
      "wholeFile": false
    }
  ],
  "impacted": [
    {
      "id": "x",
      "name": "x",
      "kind": "function",
      "path": "lib/x.rs",
      "span": "L1-L2",
      "relation": "calls",
      "depth": 1,
      "questionable": true
    }
  ],
  "modules": [
    {
      "label": "lib",
      "labelSource": "symbol",
      "key": "lib",
      "files": [
        "lib/x.rs"
      ],
      "symbols": [
        {
          "id": "x",
          "name": "x",
          "kind": "function",
          "path": "lib/x.rs",
          "span": "L1-L2",
          "relation": "calls",
          "depth": 1,
          "questionable": true
        }
      ],
      "from": [
        "src/new.rs"
      ]
    }
  ],
  "testModules": [],
  "areas": [
    {
      "label": "fn1",
      "labelSource": "symbol",
      "key": "src/",
      "files": [
        "src/new.rs"
      ],
      "seeds": 1,
      "tests": "none",
      "testFiles": [],
      "changedTestFiles": [],
      "reached": 0,
      "behavioural": 1,
      "unreached": [
        "fn1"
      ],
      "seedNames": [
        "fn1"
      ]
    }
  ],
  "strict": true,
  "outsideFocus": {
    "dirs": "lib",
    "count": 0,
    "modules": []
  }
}"#;

#[test]
fn full_report_keys_follow_fork_object_order() {
    let mut r = report();
    r.basis = "main".into();
    r.depth = Some(2);
    r.strict = true;
    let mut f = changed("src/new.rs");
    f.status = ChangeStatus::Renamed;
    f.old_path = Some("src/old.rs".into());
    let gap = LineRange {
        start: 4,
        end: 4,
        deletion: true,
    };
    let edit = LineRange {
        start: 7,
        end: 8,
        deletion: false,
    };
    f.ranges = vec![gap, edit];
    f.hunks = vec![
        Hunk {
            range: gap,
            lines: vec![HunkLine {
                n: None,
                sign: '-',
                text: "gone".into(),
            }],
            dropped: 0,
            shape: Some(HunkShape {
                removed: 1,
                blank_added: vec![],
                removed_all_blank: false,
            }),
        },
        Hunk {
            range: edit,
            lines: vec![HunkLine {
                n: Some(7),
                sign: '+',
                text: "x".into(),
            }],
            dropped: 1,
            shape: None,
        },
    ];
    r.changed.push(f);
    r.unindexed.push("new.xyz".into());
    r.deleted.push("gone.rs".into());
    r.seeds.push(Seed {
        node: node("fn1", "src/new.rs", "function", "L1-L9"),
        whole_file: false,
    });
    let mut x = hit("x", "lib/x.rs");
    x.questionable = true;
    r.impacted.push(x.clone());
    let mut m = module("lib", vec![x]);
    m.from = vec!["src/new.rs".into()];
    r.modules.push(m);
    r.areas.push(Area {
        label: "fn1".into(),
        key: "src/".into(),
        files: vec!["src/new.rs".into()],
        seeds: 1,
        tests: AreaTests::Untested,
        test_files: vec![],
        changed_test_files: vec![],
        reached: 0,
        behavioural: 1,
        unreached: vec!["fn1".into()],
        seed_names: vec!["fn1".into()],
    });
    r.outside_focus = Some(OutsideFocus {
        dirs: "lib".into(),
        count: 0,
        modules: vec![],
    });
    assert_eq!(json_report(&r), FULL);
}

#[test]
fn empty_report_has_fork_order_two_space_indent_and_null_depth() {
    assert_eq!(json_report(&report()), "{\n  \"basis\": \"HEAD\",\n  \"depth\": null,\n  \"changed\": [],\n  \"unindexed\": [],\n  \"deleted\": [],\n  \"seeds\": [],\n  \"impacted\": [],\n  \"modules\": [],\n  \"testModules\": [],\n  \"areas\": []\n}");
}
#[test]
fn hunk_text_and_internal_shape_are_omitted_without_mutating_report() {
    let mut r = report();
    let mut f = changed("a.rs");
    let range = LineRange {
        start: 4,
        end: 4,
        deletion: true,
    };
    f.ranges.push(range);
    f.hunks.push(Hunk {
        range,
        lines: vec![HunkLine {
            n: None,
            sign: '-',
            text: "secret".into(),
        }],
        dropped: 0,
        shape: None,
    });
    r.changed.push(f);
    let original = r.clone();
    assert_eq!(json_report(&r), "{\n  \"basis\": \"HEAD\",\n  \"depth\": null,\n  \"changed\": [\n    {\n      \"path\": \"a.rs\",\n      \"status\": \"modified\",\n      \"ranges\": [\n        {\n          \"start\": 4,\n          \"end\": 4,\n          \"deletion\": true\n        }\n      ],\n      \"hunks\": [\n        {\n          \"start\": 4,\n          \"end\": 4,\n          \"deletion\": true,\n          \"lines\": [\n            {\n              \"n\": null,\n              \"sign\": \"-\"\n            }\n          ],\n          \"dropped\": 0\n        }\n      ]\n    }\n  ],\n  \"unindexed\": [],\n  \"deleted\": [],\n  \"seeds\": [],\n  \"impacted\": [],\n  \"modules\": [],\n  \"testModules\": [],\n  \"areas\": []\n}");
    assert_eq!(r, original);
}
