use std::collections::BTreeMap;
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::scorecard::EntryTally;
use crate::scorecard::ExampleScore;
use crate::scorecard::LabelRow;
use crate::scorecard::LabelSet;
use crate::scorecard::score_example;

fn row(id: &str, answer: &str, symbol: &str, file: &str, line: Option<u32>) -> LabelRow {
    LabelRow { id: id.into(), answer: answer.into(), symbol: symbol.into(), file: file.into(), line }
}

fn zut_score_example() {
    for (case, labels, set, want) in [
        ("present, absent and reasons", LabelSet { example: "ex".into(), language: "rust".into(), kind: "dynamic".into(), rows: vec![
            row("q", "callers", "a", "a.rs", Some(1)), row("q", "callers", "b", "b.rs", None),
            row("r", "callers", "d", "d.rs", Some(4)), row("s", "def", "-", "-", None),
            row("q", "def", "q", "q.rs", Some(1)),
            row("q", "reasons:callers", "dynamic", "-", None), row("q", "reasons:callers", "generated", "-", None),
        ]}, AnswerSet::from([(AnswerKey::new("callers", "q"), r#"{"targets":[{"id":"q","name":"q","kind":"function","filePath":"q.rs","startLine":1}],"callers":[{"name":"a","kind":"function","filePath":"a.rs","startLine":2,"confidence":0.9},{"name":"c","kind":"function","filePath":"c.rs","startLine":3,"nameOnly":true},{"name":"decoy","kind":"function","filePath":"decoy.rs","startLine":99}],"definitions":[{"edges":[],"definition":{"id":"q","name":"q","kind":"function","filePath":"q.rs","startLine":1},"roots":["q"],"callers":[{"id":"a","name":"a","kind":"function","filePath":"a.rs","startLine":2,"confidence":0.9},{"id":"c","name":"c","kind":"function","filePath":"c.rs","startLine":3,"nameOnly":true}]}],"completeness":{"reasons":[{"kind":"dynamic"}]}}"#.into()), (AnswerKey::new("def", "q"), r#"[{"node":{"id":"q","name":"q","kind":"function","filePath":"q.rs","startLine":1},"score":1}]"#.into())]),
            ExampleScore { example: "ex".into(), language: "rust".into(), kind: "dynamic".into(),
                answers: BTreeMap::from([("callers".into(), EntryTally { expected: 3, found: 1, returned: 2, right: 1, line_differs: 1 }), ("def".into(), EntryTally { expected: 1, found: 1, returned: 1, right: 1, line_differs: 0 })]),
                bands: BTreeMap::from([(("high", false), (1, 0)), (("none", true), (0, 1))]), reasons: (1, 2),
                misses: vec!["ex callers/q: missing b b.rs:-".into(), "ex callers/q: wrong c c.rs:3".into(), "ex callers/r: no answer".into(), "ex def/s: no answer".into(), "ex reasons:callers/q: reason not named generated".into()] }),
    ] {
        assert_eq!(score_example(&labels, &set), want, "{case}");
    }
}

case_table! {
    zut_score_example,
}
