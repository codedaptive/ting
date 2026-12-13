//! split_json_key on hand-made answers: Tessera's JSON answer is the fork's plus a top-level key a json-key row
//! names, or a failure in every other case.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;
use crate::known_difference::KnownDifference;
use crate::split_json_key::split_json_key;

fn row(id: &str, key: &str, reason: &str) -> KnownDifference {
    KnownDifference {
        id: id.into(),
        normalise: None,
        answers: Vec::new(),
        json_key: Some(key.into()),
        where_shown: "w".into(),
        difference: "d".into(),
        reason: reason.into(),
        source: "s".into(),
    }
}

fn set(text: &str) -> AnswerSet {
    [(AnswerKey::new("status", "json"), text.to_string())].into_iter().collect()
}

fn differs() -> Difference {
    Difference::Differs { key: AnswerKey::new("status", "json"), line: 1, left: "l".into(), right: "r".into() }
}

fn zut_split_json_key_sets_aside_only_a_key_the_forks_answer_lacks() {
    const FORK: &str = "{\"a\":1,\"b\":[2]}\n--- stderr ---\n--- exit 0 ---\n";
    const SAVED: &str =
        "{\"a\":1,\"b\":[2],\"saved\":{\"files\":1,\"percent\":50}}\n--- stderr ---\n--- exit 0 ---\n";
    let saved = [row("38", "saved", "design")];
    let cases: [(&str, &str, &str, &[KnownDifference], Option<&str>); 8] = [
        ("saved added", FORK, SAVED, &saved, Some("#38 design")),
        (
            "another field differs too",
            FORK,
            "{\"a\":2,\"b\":[2],\"saved\":{\"files\":1}}\n--- stderr ---\n--- exit 0 ---\n",
            &saved,
            None,
        ),
        (
            "the fork has saved too",
            "{\"a\":1,\"saved\":{\"files\":0}}\n--- exit 0 ---\n",
            "{\"a\":1,\"saved\":{\"files\":1}}\n--- exit 0 ---\n",
            &saved,
            None,
        ),
        (
            "stderr and exit differ",
            FORK,
            "{\"a\":1,\"b\":[2],\"saved\":{}}\n--- stderr ---\nwarn\n--- exit 1 ---\n",
            &saved,
            None,
        ),
        ("not JSON", "a\n--- exit 0 ---\n", "b\n--- exit 0 ---\n", &saved, None),
        ("a row for another key", FORK, SAVED, &[row("39", "other", "extra")], None),
        (
            "key order differs",
            FORK,
            "{\"b\":[2],\"a\":1,\"saved\":{}}\n--- stderr ---\n--- exit 0 ---\n",
            &saved,
            None,
        ),
        (
            "two rows used",
            FORK,
            "{\"a\":1,\"extra\":true,\"b\":[2],\"saved\":{}}\n--- stderr ---\n--- exit 0 ---\n",
            &[row("38", "saved", "design"), row("39", "extra", "more")],
            Some("#38 design; #39 more"),
        ),
    ];
    let mut wrong = Vec::new();
    for (name, fork, ting, known, want) in cases {
        let got = split_json_key(vec![differs()], known, &set(fork), &set(ting));
        let expected = match want {
            Some(reason) => (vec![], vec![(differs(), reason.to_string())]),
            None => (vec![differs()], vec![]),
        };
        if got != expected {
            wrong.push(format!("{name}: got {got:?}"));
        }
    }
    let missing = Difference::MissingRight { key: AnswerKey::new("node", "x") };
    let got = split_json_key(vec![missing.clone(), differs()], &saved, &set(FORK), &set(SAVED));
    if got != (vec![missing.clone()], vec![(differs(), "#38 design".to_string())]) {
        wrong.push(format!("missing right passes through: got {got:?}"));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

case_table! {
    zut_split_json_key_sets_aside_only_a_key_the_forks_answer_lacks,
}
