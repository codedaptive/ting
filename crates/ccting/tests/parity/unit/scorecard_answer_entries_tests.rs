// codechi:test zut
use crate::scorecard::{answer_entries, ReturnedEntry};

#[test]
fn zut_answer_entries() {
    let fuzzy = serde_json::json!({"confidence":0.6,"resolvedBy":"fuzzy"});
    let callers = |kind: &str, metadata: &serde_json::Value| {
        serde_json::json!({"definitions":[{
            "definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},
            "callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}],
            "edges":[{"source":"a","target":"q","kind":kind,"metadata":metadata}]
        }]})
        .to_string()
    };
    let mut failed = Vec::new();
    for (case, answer, id, text, want) in [
        (
            "def keeps exact names and excludes files",
            "def", "run",
            r#"[{"node":{"id":"1","name":"run","kind":"function","filePath":"a.rs","startLine":3},"score":1},{"node":{"id":"2","name":"runner","kind":"function","filePath":"b.rs","startLine":4},"score":0.9},{"node":{"id":"3","name":"run","kind":"file","filePath":"c.rs","startLine":1},"score":0.8},{"node":{"id":"4","name":"run","kind":"function","filePath":"d.rs","startLine":5},"score":0.7}]"#,
            vec![
                ReturnedEntry { symbol: "run".into(), file: "a.rs".into(), line: 3, confidence: None, name_only: false },
                ReturnedEntry { symbol: "run".into(), file: "d.rs".into(), line: 5, confidence: None, name_only: false },
            ],
        ),
        (
            "def object keeps exact names and excludes files",
            "def", "run",
            r#"{"results":[{"node":{"id":"1","name":"run","kind":"function","filePath":"a.rs","startLine":3},"score":1},{"node":{"id":"2","name":"runner","kind":"function","filePath":"b.rs","startLine":4},"score":0.9},{"node":{"id":"3","name":"run","kind":"file","filePath":"c.rs","startLine":1},"score":0.8},{"node":{"id":"4","name":"run","kind":"function","filePath":"d.rs","startLine":5},"score":0.7}],"indexState":[{"folder":"fixture","revision":"abc","writes":1}]}"#,
            vec![
                ReturnedEntry { symbol: "run".into(), file: "a.rs".into(), line: 3, confidence: None, name_only: false },
                ReturnedEntry { symbol: "run".into(), file: "d.rs".into(), line: 5, confidence: None, name_only: false },
            ],
        ),
        (
            "callers use definition entries and highest source edge",
            "callers", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"callers":[{"name":"alpha","kind":"function","filePath":"a.rs","startLine":2},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}],"edges":[{"source":"a","target":"q","kind":"calls","metadata":{}},{"source":"a","target":"q","kind":"calls","metadata":{"confidence":0.6}},{"source":"a","target":"q","kind":"calls","metadata":{"confidence":0.9}},{"source":"q","target":"a","kind":"calls","metadata":{"confidence":1.0}}],"roots":["q"]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.9), name_only: false }],
        ),
        (
            "callees join target not source",
            "callees", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"callees":[{"name":"beta","kind":"function","filePath":"b.rs","startLine":4},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"edges":[{"source":"q","target":"b","kind":"calls","metadata":{"confidence":0.8}},{"source":"b","target":"q","kind":"calls","metadata":{"confidence":0.95}}],"definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},"roots":["q"],"callees":[{"id":"b","name":"beta","kind":"function","filePath":"b.rs","startLine":4}]}]}"#,
            vec![ReturnedEntry { symbol: "beta".into(), file: "b.rs".into(), line: 4, confidence: Some(0.8), name_only: false }],
        ),
        (
            "reach excludes targets and files and joins source",
            "reach", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"affected":[{"name":"query","kind":"function","filePath":"q.rs","startLine":1},{"name":"module","kind":"file","filePath":"m.rs","startLine":1},{"name":"alpha","kind":"function","filePath":"a.rs","startLine":2},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"edges":[{"source":"a","target":"q","kind":"calls","metadata":{"confidence":0.7}},{"source":"q","target":"a","kind":"calls","metadata":{"confidence":0.99}}],"definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},"roots":["q"],"affected":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},{"id":"f","name":"module","kind":"file","filePath":"m.rs","startLine":1},{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.7), name_only: false }],
        ),
        (
            "fuzzy calls are name-only",
            "callers", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"callers":[{"name":"alpha","kind":"function","filePath":"a.rs","startLine":2},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"edges":[{"source":"a","target":"q","kind":"calls","metadata":{"confidence":0.6,"resolvedBy":"fuzzy"}}],"definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},"roots":["q"],"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.6), name_only: true }],
        ),
        (
            "cross-file exact-match calls are name-only",
            "callers", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"callers":[{"name":"alpha","kind":"function","filePath":"a.rs","startLine":2},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"edges":[{"source":"a","target":"q","kind":"calls","metadata":{"confidence":0.8,"resolvedBy":"exact-match"}}],"definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},"roots":["q"],"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.8), name_only: true }],
        ),
        (
            "same-file exact-match calls are not name-only",
            "callers", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"a.rs","startLine":1}],"callers":[{"name":"alpha","kind":"function","filePath":"a.rs","startLine":2},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"edges":[{"source":"a","target":"q","kind":"calls","metadata":{"confidence":0.8,"resolvedBy":"exact-match"}}],"definition":{"id":"q","name":"query","kind":"function","filePath":"a.rs","startLine":1},"roots":["q"],"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.8), name_only: false }],
        ),
        (
            "cross-file exact-match imports are name-only",
            "callers", "query",
            callers("imports", &serde_json::json!({"confidence":0.8,"resolvedBy":"exact-match"})).as_str(),
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.8), name_only: true }],
        ),
        (
            "same-file exact-match imports are name-only",
            "callers", "query",
            r#"{"definitions":[{"definition":{"id":"q","name":"query","kind":"function","filePath":"a.rs","startLine":1},"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}],"edges":[{"source":"a","target":"q","kind":"imports","metadata":{"confidence":0.8,"resolvedBy":"exact-match"}}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.8), name_only: true }],
        ),
        (
            "fuzzy references are name-only",
            "callers", "query",
            callers("references", &fuzzy).as_str(),
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.6), name_only: true }],
        ),
        (
            "contains are not name-only",
            "callers", "query",
            callers("contains", &fuzzy).as_str(),
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.6), name_only: false }],
        ),
        (
            "fuzzy imports are name-only",
            "callers", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"callers":[{"name":"alpha","kind":"function","filePath":"a.rs","startLine":2},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"edges":[{"source":"a","target":"q","kind":"imports","metadata":{"confidence":0.6,"resolvedBy":"fuzzy"}}],"definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},"roots":["q"],"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.6), name_only: true }],
        ),
        (
            "fuzzy exports are not name-only",
            "callers", "query",
            callers("exports", &fuzzy).as_str(),
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.6), name_only: false }],
        ),
        (
            "cross-file function-ref references are name-only",
            "callers", "query",
            callers("references", &serde_json::json!({"resolvedBy":"function-ref"})).as_str(),
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: None, name_only: true }],
        ),
        (
            "same-file function-ref references are not name-only",
            "callers", "query",
            r#"{"definitions":[{"definition":{"id":"q","name":"query","kind":"function","filePath":"a.rs","startLine":1},"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2}],"edges":[{"source":"a","target":"q","kind":"references","metadata":{"resolvedBy":"function-ref"}}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: None, name_only: false }],
        ),
        (
            "entry marks override edge marks",
            "callers", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"callers":[{"name":"alpha","kind":"function","filePath":"a.rs","startLine":2,"confidence":0.4,"nameOnly":false},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"edges":[{"source":"a","target":"q","kind":"calls","metadata":{"confidence":0.9,"resolvedBy":"fuzzy"}}],"definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},"roots":["q"],"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":2,"confidence":0.4,"nameOnly":false}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 2, confidence: Some(0.4), name_only: false }],
        ),
        (
            "caller repeated under two definitions keeps both occurrences",
            "callers", "query",
            r#"{"targets":[{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2}],"callers":[{"name":"alpha","kind":"function","filePath":"a.rs","startLine":3},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"definition":{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},"roots":["q1"],"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":3}],"edges":[{"source":"a","target":"q1","kind":"calls","metadata":{"confidence":0.8}}]},{"definition":{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2},"roots":["q2"],"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":3}],"edges":[{"source":"a","target":"q2","kind":"calls","metadata":{"confidence":0.9}}]}]}"#,
            vec![
                ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 3, confidence: Some(0.8), name_only: false },
                ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 3, confidence: Some(0.9), name_only: false },
            ],
        ),
        (
            "caller without an edge in its definition ignores another definition's edge",
            "callers", "query",
            r#"{"targets":[{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2}],"definitions":[{"definition":{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},"roots":["q1"],"callers":[{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":3}],"edges":[]},{"definition":{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2},"roots":["q2"],"callers":[],"edges":[{"source":"a","target":"q2","kind":"calls","metadata":{"confidence":0.9}}]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 3, confidence: None, name_only: false }],
        ),
        (
            "reach excludes another target inside a definition",
            "reach", "query",
            r#"{"targets":[{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2}],"affected":[{"name":"query","kind":"function","filePath":"q2.rs","startLine":2},{"name":"alpha","kind":"function","filePath":"a.rs","startLine":3},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"definition":{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},"roots":["q1"],"affected":[{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2},{"id":"a","name":"alpha","kind":"function","filePath":"a.rs","startLine":3}],"edges":[{"source":"a","target":"q1","kind":"calls","metadata":{"confidence":0.7}}]},{"definition":{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2},"roots":["q2"],"affected":[],"edges":[]}]}"#,
            vec![ReturnedEntry { symbol: "alpha".into(), file: "a.rs".into(), line: 3, confidence: Some(0.7), name_only: false }],
        ),
        (
            "reach keeps another target with an outgoing edge",
            "reach", "query",
            r#"{"targets":[{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2}],"affected":[{"name":"query","kind":"function","filePath":"q1.rs","startLine":1},{"name":"query","kind":"function","filePath":"q2.rs","startLine":2}],"definitions":[{"definition":{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},"roots":["q1"],"affected":[{"id":"q1","name":"query","kind":"function","filePath":"q1.rs","startLine":1},{"id":"q2","name":"query","kind":"function","filePath":"q2.rs","startLine":2}],"edges":[{"source":"q2","target":"q1","kind":"calls","metadata":{"confidence":0.8}}]}]}"#,
            vec![ReturnedEntry { symbol: "query".into(), file: "q2.rs".into(), line: 2, confidence: Some(0.8), name_only: false }],
        ),
        (
            "reach keeps a self-calling root",
            "reach", "query",
            r#"{"targets":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"affected":[{"name":"query","kind":"function","filePath":"q.rs","startLine":1}],"definitions":[{"definition":{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1},"roots":["q"],"affected":[{"id":"q","name":"query","kind":"function","filePath":"q.rs","startLine":1}],"edges":[{"source":"q","target":"q","kind":"calls","metadata":{"confidence":0.9}}]}]}"#,
            vec![ReturnedEntry { symbol: "query".into(), file: "q.rs".into(), line: 1, confidence: Some(0.9), name_only: false }],
        ),
        (
            "text fallback",
            "callers", "query", "- beta (function) - b.rs:2 [name only]",
            vec![ReturnedEntry { symbol: "beta".into(), file: "b.rs".into(), line: 2, confidence: None, name_only: true }],
        ),
    ] {
        if std::panic::catch_unwind(|| assert_eq!(answer_entries(answer, id, text), want, "{case}")).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
