use crate::answer_key::AnswerKey;
use crate::compare_answer_dirs::compare_answer_dirs;
use crate::difference::Difference;
use crate::known_difference::KnownDifference;
use crate::render_parity_report::render_parity_report;
use crate::tally_tools::tally_tools;
use crate::test_dir::TestDir;

fn zit_compare_answer_dirs_uses_cli_for_unskipped_missing_left_answer() {
    let left = TestDir::new("compare-cli-unskipped-left");
    let right = TestDir::new("compare-cli-unskipped-right");
    let cli = TestDir::new("compare-cli-unskipped-cli");
    right.write("context/outbox.txt", "same answer\n");
    cli.write("context/outbox.txt", "same answer\n");

    let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", Some(&cli.path)).unwrap();
    assert_eq!(outcome.cli, vec![AnswerKey::new("context", "outbox")]);
    assert!(outcome.differences.is_empty());
    assert!(outcome.skipped.is_empty());
}

fn zit_compare_answer_dirs_leaves_missing_answer_for_tool_left_answers_as_difference() {
    let left = TestDir::new("compare-cli-known-tool-left");
    let right = TestDir::new("compare-cli-known-tool-right");
    let cli = TestDir::new("compare-cli-known-tool-cli");
    left.write("search/a.txt", "same answer\n");
    right.write("search/a.txt", "same answer\n");
    right.write("search/b.txt", "right answer\n");
    cli.write("search/b.txt", "cli answer\n");

    let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", Some(&cli.path)).unwrap();
    assert!(outcome.cli.is_empty());
    assert_eq!(outcome.differences, vec![(Difference::MissingLeft {
        key: AnswerKey::new("search", "b"),
    }, None)]);
}

fn compare_answer_dirs_both_skips_choose_left_reason_and_report_once() {
    let left = TestDir::new("compare-dirs-both-left");
    let right = TestDir::new("compare-dirs-both-right");
    left.write("skipped.tsv", "# tool\tquery\treason\ncheckpoint\tplain\tleft reason\n");
    right.write("skipped.tsv", "# tool\tquery\treason\ncheckpoint\tplain\tright reason\n");

    let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).unwrap();
    assert_eq!(outcome.skipped, vec![(AnswerKey::new("checkpoint", "plain"), "left reason".into())]);
    assert!(outcome.differences.is_empty());
    let tallies = tally_tools(&outcome);
    let row = tallies.iter().find(|row| row.tool == "checkpoint").unwrap();
    assert_eq!((row.skipped, row.compared), (1, 0));
    let report = render_parity_report(&outcome, "2026-11-05", "test", None);
    let section = report.split_once("## Skipped (1)\n").unwrap().1;
    assert!(section.contains("- checkpoint/plain: left reason\n"));
}

fn compare_answer_dirs_reads_each_sides_skips_for_missing_answers() {
    let left = TestDir::new("compare-dirs-sided-left");
    let right = TestDir::new("compare-dirs-sided-right");
    left.write("skipped.tsv", "# tool\tquery\treason\nfiles\tleft-missing\tleft unavailable\n");
    right.write("skipped.tsv", "# tool\tquery\treason\nnode\tright-missing\tright unavailable\n");
    right.write("files/left-missing.txt", "right answer\n");
    left.write("node/right-missing.txt", "left answer\n");

    let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).unwrap();
    assert!(outcome.differences.is_empty());
    let mut skipped = outcome.skipped;
    skipped.sort();
    assert_eq!(skipped, vec![
        (AnswerKey::new("files", "left-missing"), "left unavailable".into()),
        (AnswerKey::new("node", "right-missing"), "right unavailable".into()),
    ]);
}

fn compare_answer_dirs_absent_skip_files_leave_missing_right_as_difference() {
    let left = TestDir::new("compare-dirs-no-skips-left");
    let right = TestDir::new("compare-dirs-no-skips-right");
    left.write("node/only-left.txt", "answer\n");

    let outcome = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).unwrap();
    assert!(outcome.skipped.is_empty());
    assert_eq!(outcome.differences, vec![(Difference::MissingRight {
        key: AnswerKey::new("node", "only-left"),
    }, None)]);
}

fn compare_answer_dirs_unreadable_skip_file_returns_path_error_on_either_side() {
    for bad_left in [true, false] {
        let left = TestDir::new("compare-dirs-unreadable-left");
        let right = TestDir::new("compare-dirs-unreadable-right");
        let bad = if bad_left { &left } else { &right };
        let path = bad.path.join("skipped.tsv");
        std::fs::create_dir(&path).unwrap();

        let error = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).err().unwrap();
        assert!(error.contains(&path.to_string_lossy().into_owned()), "{error}");
    }
}

fn compare_answer_dirs_malformed_skip_file_returns_path_error_on_either_side() {
    for bad_left in [true, false] {
        let left = TestDir::new("compare-dirs-malformed-left");
        let right = TestDir::new("compare-dirs-malformed-right");
        let bad = if bad_left { &left } else { &right };
        bad.write("skipped.tsv", "# tool\tquery\treason\nmissing-fields\n");

        let error = compare_answer_dirs(&left.path, &right.path, &[], "corpus", None).err().unwrap();
        assert!(error.contains(&bad.path.join("skipped.tsv").to_string_lossy().into_owned()), "{error}");
        assert!(error.contains("line 2"), "{error}");
    }
}

fn compare_answer_dirs_missing_set_returns_directory_error_on_either_side() {
    let left = TestDir::new("compare-dirs-missing-left");
    let right = TestDir::new("compare-dirs-missing-right");
    for bad_left in [true, false] {
        let missing = if bad_left { left.path.join("absent") } else { right.path.join("absent") };
        let (left_path, right_path) = if bad_left {
            (missing.as_path(), right.path.as_path())
        } else {
            (left.path.as_path(), missing.as_path())
        };
        let error = compare_answer_dirs(left_path, right_path, &[], "corpus", None).err().unwrap();
        assert!(error.contains(&missing.to_string_lossy().into_owned()), "{error}");
    }
}

fn compare_answer_dirs_uses_known_differences_and_language() {
    let left = TestDir::new("compare-dirs-known-left");
    let right = TestDir::new("compare-dirs-known-right");
    left.write("search/known.txt", "answer\n");
    let known = [KnownDifference {
        id: "1".into(),
        normalise: None,
        answers: vec!["search/known@corpus".into()],
        json_key: None,
        where_shown: "".into(),
        difference: "".into(),
        reason: "kernel".into(),
        source: "".into(),
    }];

    let outcome = compare_answer_dirs(&left.path, &right.path, &known, "corpus", None).unwrap();
    assert!(outcome.differences.is_empty());
    assert_eq!(outcome.known, vec![(Difference::MissingRight {
        key: AnswerKey::new("search", "known"),
    }, "#1 kernel".into())]);
    let other = compare_answer_dirs(&left.path, &right.path, &known, "other", None).unwrap();
    assert!(other.known.is_empty());
    assert_eq!(other.differences, vec![(Difference::MissingRight {
        key: AnswerKey::new("search", "known"),
    }, None)]);
}

case_table! {
    zit_compare_answer_dirs_uses_cli_for_unskipped_missing_left_answer,
    zit_compare_answer_dirs_leaves_missing_answer_for_tool_left_answers_as_difference,
    compare_answer_dirs_both_skips_choose_left_reason_and_report_once,
    compare_answer_dirs_reads_each_sides_skips_for_missing_answers,
    compare_answer_dirs_absent_skip_files_leave_missing_right_as_difference,
    compare_answer_dirs_unreadable_skip_file_returns_path_error_on_either_side,
    compare_answer_dirs_malformed_skip_file_returns_path_error_on_either_side,
    compare_answer_dirs_missing_set_returns_directory_error_on_either_side,
    compare_answer_dirs_uses_known_differences_and_language,
}
