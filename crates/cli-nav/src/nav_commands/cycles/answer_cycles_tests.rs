// codechi:test rit
//! The cycles answer over an opened index: report, its index state and status, read through the real store
//! (SPEC-ting-server rules 53, 54 and 56).

use super::answer_cycles;

mod integration {
    use super::*;
    use super::super::super::support::{set_index_job, NavArgs};
    use ::cli_support::UNICODE_GLYPHS;
    use ::shared::{Edge, Language, NodeKind};
    use ::store::StateRead;
    use ::tool_support::project::test_project::{file_record, node, TestProject};
    use serde_json::json;

    /// `src/a.ts` and `src/b.ts`, with import edges both ways when `cycle`; only `src/a.ts` has a file record,
    /// and its file on disk differs from it. The index's last job finished or, when not `finished`, was begun and
    /// never finished.
    fn project(label: &str, cycle: bool, finished: bool) -> TestProject {
        let ts = Language::Typescript;
        let nodes = [node("a", NodeKind::File, "src/a.ts", ts), node("b", NodeKind::File, "src/b.ts", ts)];
        let edge = |source: &str, target: &str| -> Edge {
            serde_json::from_value(json!({"source": source, "target": target, "kind": "imports"})).unwrap()
        };
        let edges = if cycle { vec![edge("a", "b"), edge("b", "a")] } else { Vec::new() };
        let p = TestProject::with_rows(label, &nodes, &edges, &[file_record("src/a.ts", ts, 1)], false);
        std::fs::create_dir(p.root().join("src")).unwrap();
        std::fs::write(p.root().join("src/a.ts"), "import './b';\n").unwrap();
        set_index_job(p.root(), finished);
        p
    }

    /// The write count of `p`'s one layer, read from its index, which records no revision.
    fn writes(p: &TestProject) -> u64 {
        let opened = p.open();
        let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
        opened.close().unwrap();
        assert_eq!(states[0].recorded_revision, None);
        states[0].writes
    }

    fn answer(p: &TestProject, json: bool) -> (Result<i32, String>, String) {
        let opened = p.open();
        let mut options = NavArgs::default();
        if json {
            options.options.insert("--json".to_string(), "true".to_string());
        }
        let mut out = Vec::new();
        let status = answer_cycles(&opened, &options, &UNICODE_GLYPHS, &mut out);
        opened.close().unwrap();
        (status, String::from_utf8(out).unwrap())
    }

    #[test]
    fn zit_answer_cycles_reports_waiting_references() {
        let fixture = project("cycles-waiting", false, true);
        fixture.leave_unfinished(2);
        let (status, out) = answer(&fixture, true);
        assert_eq!(status, Ok(0));
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            value["completeness"]["reasons"][0]["detail"],
            "the index's last build or sync did not finish, and a sync is finishing it: 2 references wait for resolution"
        );
        let (status, text) = answer(&fixture, false);
        assert_eq!(status, Ok(0));
        assert!(text.lines().any(|line| line == "May be missing edges: the index's last build or sync did not finish, and a sync is finishing it: 2 references wait for resolution"), "{text}");
    }

    #[test]
    fn rit_answer_cycles() {
        // fork 4fdda779 src/bin/codegraph.ts:3176-3192: the report, exit 1 with cycles and 0 without; rule 53's
        // state of the test store (no revision, its write count), and the named file that differs on disk; rule 56's
        let detail = "the index's last build or sync did not finish, and a sync is finishing it";
        let indexes = [
            ("finished", true, String::new(), String::new()),
            (
                "unfinished",
                false,
                format!("May be missing edges: {detail}\n"),
                format!("\"completeness\": {{\n    \"complete\": false,\n    \"reasons\": [\n      {{\n        \"kind\": \"incomplete-index\",\n        \"detail\": \"{detail}\"\n      }}\n    ]\n  }},\n  "),
            ),
        ];
        for (index, finished, line, member) in indexes {
            let none = project(&format!("cycles-answer-none-{index}"), false, finished);
            let cycle = project(&format!("cycles-answer-cycle-{index}"), true, finished);
            let state = |p: &TestProject| {
                format!("\"indexState\": [\n    {{\n      \"folder\": {},\n      \"revision\": null,\n      \"writes\": {}\n    }}\n  ]",
                    json!(p.root().to_string_lossy()), writes(p))
            };
            let rows: Vec<(&str, &TestProject, bool, i32, String)> = vec![
                ("text none", &none, false, 0, format!("✓ No circular imports found\n\n{line}Index: no revision write {}\n", writes(&none))),
                ("json none", &none, true, 0, format!("{{\n  \"count\": 0,\n  \"cycles\": [],\n  {member}{}\n}}\n", state(&none))),
                ("text cycle", &cycle, false, 1, format!(
                    "\nCircular imports: 1 group, 2 files\n\n1. 2 files\n   src/a.ts\n   src/b.ts\n\n{line}Stale: src/a.ts\nIndex: no revision write {}\n",
                    writes(&cycle))),
                ("json cycle", &cycle, true, 1, format!(
                    "{{\n  \"count\": 1,\n  \"cycles\": [\n    [\n      \"src/a.ts\",\n      \"src/b.ts\"\n    ]\n  ],\n  {member}{},\n  \"staleFiles\": [\n    \"src/a.ts\"\n  ]\n}}\n",
                    state(&cycle))),
            ];
            for (name, p, json, status, expected) in rows {
                assert_eq!(answer(p, json), (Ok(status), expected), "{index}: {name}");
            }
        }
    }
}
