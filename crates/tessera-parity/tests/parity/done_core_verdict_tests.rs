use crate::answer_key::AnswerKey;
use crate::compare_answer_dirs::compare_answer_dirs;
use crate::correct_answer::CorrectAnswer;
use crate::difference::Difference;
use crate::known_difference::KnownDifference;
use crate::load_answer_set::load_answer_set;
use crate::split_better::split_better;
use crate::test_dir::TestDir;

const CALLERS_LEFT: &str = "**Callers of insertEntry — 1 distinct definition**\n\n**OutboxStore::insertEntry** (method) — Sources/OutboxStore.swift:444\n- append (method) - Sources/OutboxStore.swift:97\n--- exit 0 ---\n";
const CALLERS_RIGHT: &str = "**Callers of insertEntry — 1 distinct definition**\n\n**OutboxStore::insertEntry** (method) — Sources/OutboxStore.swift:444\n- append (method) - Sources/OutboxStore.swift:98\n--- exit 0 ---\n";
const SEARCH_LEFT: &str = "**Search Results (1 found)**\n\n**CodexMemoryStore** (enum)\nSources/CodexMemory.swift:110\n--- exit 0 ---\n";
const SEARCH_RIGHT: &str = "**Results for CodexMemoryStore**\n\n**CodexMemoryStore** (enum)\nSources/CodexMemory.swift:110\n--- exit 0 ---\n";
const JSON_LEFT: &str = "[{\"node\":{\"name\":\"CodexMemoryStore\",\"filePath\":\"Sources/CodexMemory.swift\",\"startLine\":110},\"score\":33.8}]\n--- exit 0 ---\n";
const JSON_RIGHT: &str = "[{\"node\":{\"name\":\"CodexMemoryStore\",\"filePath\":\"Sources/CodexMemory.swift\",\"startLine\":110},\"score\":23.7}]\n--- exit 0 ---\n";

fn zit_core_difference_is_judged() {
    let left = TestDir::new("done-core-difference-left");
    let right = TestDir::new("done-core-difference-right");
    left.write("callers/x.txt", CALLERS_LEFT);
    right.write("callers/x.txt", CALLERS_RIGHT);
    let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).unwrap();
    assert_eq!(outcome.differences.len(), 1);
    assert_eq!(outcome.differences[0].0.key(), &AnswerKey::new("callers", "x"));
    assert!(outcome.reported.is_empty());
}

fn zit_same_entries_in_different_wording_are_reported() {
    for (case, left_text, right_text) in [
        ("mcp-header", SEARCH_LEFT, SEARCH_RIGHT),
        ("json-score", JSON_LEFT, JSON_RIGHT),
    ] {
        let left = TestDir::new("done-same-left");
        let right = TestDir::new("done-same-right");
        left.write("search/x.txt", left_text);
        right.write("search/x.txt", right_text);
        let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).unwrap();
        assert!(outcome.differences.is_empty(), "{case}: {:?}", outcome.differences);
        assert_eq!(outcome.reported.len(), 1, "{case}");
        assert_eq!(outcome.reported[0].0.key(), &AnswerKey::new("search", "x"), "{case}");
        assert_eq!(outcome.reported[0].1, "same definition entries", "{case}");
    }
}

fn zit_known_row_covers_core_difference_before_judging() {
    let left = TestDir::new("done-known-left");
    let right = TestDir::new("done-known-right");
    left.write("callers/x.txt", CALLERS_LEFT);
    right.write("callers/x.txt", CALLERS_RIGHT);
    let known = [KnownDifference {
        id: "1".into(), normalise: None, answers: vec!["callers/x@corpus".into()], json_key: None,
        where_shown: "".into(), difference: "".into(), reason: "kernel".into(), source: "".into(),
    }];
    let outcome = compare_answer_dirs(&left.path, &right.path, &known, "corpus", None).unwrap();
    assert!(outcome.differences.is_empty());
    assert!(outcome.reported.is_empty());
    assert_eq!(outcome.known.len(), 1);
    assert_eq!(outcome.known[0].0.key(), &AnswerKey::new("callers", "x"));
    assert_eq!(outcome.known[0].1, "#1 kernel");
}

fn zit_better_requires_a_fact_for_this_key_shown_only_on_the_right() {
    for (case, fact_key, fact_line, has_fact, is_better) in [
        ("right-only", "x", "98", true, true),
        ("no-fact", "x", "98", false, false),
        ("other-key", "other", "98", true, false),
        ("both", "x", "444", true, false),
        ("neither", "x", "123", true, false),
    ] {
        let left = TestDir::new("done-better-left");
        let right = TestDir::new("done-better-right");
        left.write("callers/x.txt", CALLERS_LEFT);
        right.write("callers/x.txt", CALLERS_RIGHT);
        if fact_key == "other" { right.write("callers/other.txt", CALLERS_RIGHT); }
        let known = [KnownDifference {
            id: "2".into(), normalise: None, answers: vec!["callers/other@corpus".into()], json_key: None,
            where_shown: "".into(), difference: "".into(), reason: "kernel".into(), source: "".into(),
        }];
        let outcome = compare_answer_dirs(&left.path, &right.path, &known, "corpus", None).unwrap();
        assert_eq!(outcome.differences.len(), 1, "{case}");
        let (name, line) = if fact_line == "444" { ("OutboxStore::insertEntry", fact_line) } else { ("append", fact_line) };
        let facts = if has_fact { vec![CorrectAnswer {
            id: "call".into(), answer: AnswerKey::new("callers", fact_key), under: "mcp-text".into(),
            fields: vec![("name".into(), name.into()), ("filePath".into(), "Sources/OutboxStore.swift".into()), ("line".into(), line.into())],
        }] } else { vec![] };
        let (judged, better) = split_better(outcome.differences, &facts, &load_answer_set(&left.path).unwrap(), &load_answer_set(&right.path).unwrap());
        if is_better {
            assert!(judged.is_empty(), "{case}");
            assert_eq!(better.len(), 1, "{case}");
            assert_eq!(better[0].0.key(), &AnswerKey::new("callers", "x"), "{case}");
            assert_eq!(better[0].1, "better: correct call", "{case}");
        } else {
            assert!(better.is_empty(), "{case}");
            assert_eq!(judged.len(), 1, "{case}");
            assert_eq!(judged[0].0.key(), &AnswerKey::new("callers", "x"), "{case}");
        }
    }
}

fn zit_non_core_differences_are_reported_not_judged() {
    for (tool, query, missing_left) in [
        ("status", "text", false), ("files", "x", false), ("explore", "x", false),
        ("grep", "x", false), ("node", "commands-mod-lines", false), ("graph", "q", true),
    ] {
        let left = TestDir::new("done-noncore-left");
        let right = TestDir::new("done-noncore-right");
        let file = format!("{tool}/{query}.txt");
        if !missing_left { left.write(&file, "left output\n"); }
        right.write(&file, "right output\n");
        let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).unwrap();
        assert!(outcome.differences.is_empty(), "{tool}/{query}");
        assert_eq!(outcome.reported.len(), 1, "{tool}/{query}");
        assert_eq!(outcome.reported[0].0.key(), &AnswerKey::new(tool, query), "{tool}/{query}");
        assert_eq!(outcome.reported[0].1, "not a core answer", "{tool}/{query}");
        if missing_left { assert!(matches!(outcome.reported[0].0, Difference::MissingLeft { .. })); }
    }
}

fn zit_answers_with_no_entries() {
    let mut failures = Vec::new();
    for (case, left_text, right_text, judged) in [
        ("unplaceable", "unrecognised left answer\n--- exit 0 ---\n", "unrecognised right answer\n--- exit 0 ---\n", true),
        ("said-none", "No callers found for \"x\"\n--- exit 0 ---\n", "No symbol \"x\" found in the index\n--- exit 0 ---\n", false),
        ("failed", "No callers found for \"x\"\n--- exit 1 ---\n", "No symbol \"x\" found in the index\n--- exit 0 ---\n", true),
    ] {
        let left = TestDir::new(&format!("done-no-entries-{case}-left"));
        let right = TestDir::new(&format!("done-no-entries-{case}-right"));
        left.write("callers/x.txt", left_text);
        right.write("callers/x.txt", right_text);
        let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).unwrap();
        let got = (
            outcome.differences.iter().map(|(difference, _)| difference.key().clone()).collect::<Vec<_>>(),
            outcome.reported.iter().map(|(difference, reason)| (difference.key().clone(), reason.as_str())).collect::<Vec<_>>(),
        );
        let key = AnswerKey::new("callers", "x");
        let want = if judged { (vec![key], vec![]) } else { (vec![], vec![(key, "same callers entries")]) };
        if got != want { failures.push(format!("{case}: got {got:?}, want {want:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

case_table! {
    zit_core_difference_is_judged,
    zit_same_entries_in_different_wording_are_reported,
    zit_known_row_covers_core_difference_before_judging,
    zit_better_requires_a_fact_for_this_key_shown_only_on_the_right,
    zit_non_core_differences_are_reported_not_judged,
    zit_answers_with_no_entries,
}
