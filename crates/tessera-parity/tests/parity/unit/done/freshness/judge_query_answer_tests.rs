use crate::done::RuleOutcome;
use crate::done::freshness::judge_query_answer;

const HEAD: &str = "4e076e80da2779acfb84086b17f6173b0df5568e";

fn zut_judge_query_answer() {
    for (case, answer, raw, expected) in [
        (
            "a settled text answer",
            "callers/insert-entry",
            "- a (method) - a.swift:3\n\nComplete.\nIndex: 4e076e80da2779acfb84086b17f6173b0df5568e write 1\n--- exit 0 ---\n",
            vec![(53, Some(4), None), (52, Some(4), None)],
        ),
        (
            "a settled JSON answer naming a short revision",
            "callers/insert-entry-json",
            "{\n  \"callers\": [],\n  \"indexState\": [{\"folder\": \"/r\", \"revision\": \"4e076e8\", \"writes\": 1}]\n}\n--- exit 0 ---\n",
            vec![(53, Some(3), None), (52, Some(3), None)],
        ),
        (
            "a stale file on a clone nothing changed",
            "explore/q",
            "body\n\nStale: a.swift\nIndex: 4e076e80da2779acfb84086b17f6173b0df5568e write 1\n--- exit 0 ---\n",
            vec![(53, Some(4), Some("lists 1 stale")), (52, Some(4), None)],
        ),
        (
            "spec: no revision, write 0",
            "node/q",
            "body\n\nIndex: no revision write 0\n--- exit 0 ---\n",
            vec![(53, Some(3), None), (52, Some(3), Some("names revision no revision"))],
        ),
        (
            "the HEAD at write 0",
            "node/q",
            "body\n\nIndex: 4e076e8 write 0\n--- exit 0 ---\n",
            vec![(53, Some(3), None), (52, Some(3), Some("names write 0"))],
        ),
        (
            "no state named: rule 53 alone",
            "status/text",
            "Index Statistics:\n- files: 3\n--- exit 0 ---\n",
            vec![(53, None, Some("names no index state"))],
        ),
    ] {
        let got: Vec<_> = judge_query_answer(answer, raw, HEAD)
            .into_iter()
            .map(|verdict| (verdict.rule, verdict.line, verdict.outcome, verdict.answer))
            .collect();
        assert_eq!(got.len(), expected.len(), "{case}: {got:?}");
        for ((rule, line, outcome, id), (want_rule, want_line, want_failure)) in got.into_iter().zip(expected) {
            assert_eq!((rule, line, id.as_str()), (want_rule, want_line, answer), "{case}");
            match (outcome, want_failure) {
                (RuleOutcome::Pass, None) => {}
                (RuleOutcome::Fail(why), Some(words)) => assert!(why.starts_with(words), "{case}: rule {rule}: {why}"),
                (got, want) => panic!("{case}: rule {rule}: outcome {got:?}, expected {want:?}"),
            }
        }
    }
}

case_table! {
    zut_judge_query_answer,
}
