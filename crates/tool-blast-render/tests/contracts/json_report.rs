use blast_store_fake::node;
use crate::test_support::{changed, hit, module, report};
use tool_blast_radius::{Area, AreaTests, OutsideFocus, Seed};
use tool_blast_render::json_report;
use tool_support::queries_shared::{ChangeStatus, Hunk, HunkLine, HunkShape, LineRange};
#[test]
fn report_keeps_ranges_origins_marks_and_focus_but_omits_source() {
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
    let original = r.clone();
    let value: serde_json::Value = serde_json::from_str(&json_report(&r)).unwrap();
    super::check_report_keys(&value);
    assert_eq!(value["changed"][0]["oldPath"], "src/old.rs");
    let hunks = &value["changed"][0]["hunks"];
    assert_eq!(hunks[0]["deletion"], true);
    assert_eq!(hunks[0]["lines"][0], serde_json::json!({"n": null, "sign": "-"}));
    assert!(hunks[0].get("shape").is_none());
    assert!(hunks[1].get("deletion").is_none());
    assert_eq!(hunks[1]["dropped"], 1);
    assert_eq!(value["impacted"][0]["questionable"], true);
    assert_eq!(value["modules"][0]["from"], serde_json::json!(["src/new.rs"]));
    assert_eq!(value["areas"][0]["tests"], "none");
    assert_eq!(value["outsideFocus"]["count"], 0);
    assert_eq!(value["strict"], true);
    assert_eq!(r, original);
}

#[test]
fn unbounded_reports_omit_inactive_flags() {
    let mut r = report();
    r.impacted.push(hit("a", "lib/a.rs"));
    let value: serde_json::Value = serde_json::from_str(&json_report(&r)).unwrap();
    assert!(value["depth"].is_null());
    assert!(value.get("strict").is_none() && value.get("outsideFocus").is_none());
    assert!(value["impacted"][0].get("questionable").is_none());
}
