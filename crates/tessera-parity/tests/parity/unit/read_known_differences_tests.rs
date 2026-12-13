//! Reading the known-differences list on hand-made rows: answer patterns, normalise mappings, and errors naming their line.
use crate::known_difference::KnownDifference;
use crate::read_known_differences::read_known_differences;

fn row(handling: &str) -> String {
    format!("7\t{handling}\twhere\twhat\twhy\tsource\n")
}

fn zut_an_answers_row_is_read_with_its_patterns() {
    let got = read_known_differences(&format!(
        "# c\n\n{}",
        row("answers:search/type@swift,*/*@rust")
    ))
    .unwrap();
    assert_eq!(
        got,
        vec![KnownDifference {
            id: "7".into(),
            normalise: None,
            answers: vec!["search/type@swift".into(), "*/*@rust".into()],
            json_key: None,
            where_shown: "where".into(),
            difference: "what".into(),
            reason: "why".into(),
            source: "source".into(),
        }]
    );
}

fn zut_a_normalise_row_reads_its_mapping_with_spaces_spelled_out() {
    for (handling, from, to) in [
        ("normalise:tessera\\s=>codegraph\\s", "tessera ", "codegraph "),
        ("normalise:.ccting/=>.codegraph/", ".ccting/", ".codegraph/"),
        (
            "normalise:**Index built with:** Ting v=>**Index built with:** CodeGraph v",
            "**Index built with:** Ting v",
            "**Index built with:** CodeGraph v",
        ),
    ] {
        let got = read_known_differences(&row(handling)).unwrap();
        assert_eq!(got[0].normalise, Some((from.into(), to.into())), "{handling}");
        assert!(got[0].answers.is_empty(), "{handling}");
    }
}

fn zut_a_json_key_row_reads_its_one_key_or_is_an_error_naming_its_line() {
    let bad = "known differences line 1: json-key wants one non-empty key, no comma or space";
    let mut wrong = Vec::new();
    for (handling, want) in [
        ("json-key:saved", Ok((None, Vec::new(), Some("saved".to_string())))),
        ("json-key:", Err(bad.to_string())),
        ("json-key:saved,other", Err(bad.to_string())),
        ("json-key:saved other", Err(bad.to_string())),
    ] {
        let got = read_known_differences(&row(handling))
            .map(|rows| (rows[0].normalise.clone(), rows[0].answers.clone(), rows[0].json_key.clone()));
        if got != want {
            wrong.push(format!("{handling}: got {got:?}, want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn zut_answers_dash_names_no_answer() {
    assert!(read_known_differences(&row("answers:-")).unwrap()[0]
        .answers
        .is_empty());
}

fn zut_malformed_rows_are_errors_naming_their_line() {
    assert_eq!(
        read_known_differences("# c\n1\tanswers:-\twhere\n").unwrap_err(),
        "known differences line 2: want id, handling, where, difference, reason, source"
    );
    assert!(read_known_differences(&row("answers:search-type")).is_err());
    assert!(read_known_differences(&row("answers:search/type@")).is_err());
    assert!(read_known_differences(&row("normalise:tessera")).is_err());
    assert!(read_known_differences(&row("normalise:=>codegraph")).is_err());
    assert!(read_known_differences(&row("excuse:everything")).is_err());
}

fn zut_a_normalise_row_starting_backslash_x_is_refused_naming_its_line() {
    let mut failures = Vec::new();
    for (text, expected) in [
        (
            row("normalise:\\Xfoo=>bar"),
            Err("known differences line 1: normalise \\X is not a row form (output_text_strips' expanding regex)"
                .to_string()),
        ),
        (
            format!("# c\n{}", row("normalise:\\Xfoo=>bar")),
            Err("known differences line 2: normalise \\X is not a row form (output_text_strips' expanding regex)"
                .to_string()),
        ),
        (
            row("normalise:\\Qfoo=>bar"),
            Ok(Some(("\\Qfoo".to_string(), "bar".to_string()))),
        ),
    ] {
        let got = read_known_differences(&text).map(|rows| rows[0].normalise.clone());
        if got != expected {
            failures.push(format!("{text:?}: got {got:?}, want {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

case_table! {
    zut_an_answers_row_is_read_with_its_patterns,
    zut_a_normalise_row_reads_its_mapping_with_spaces_spelled_out,
    zut_a_json_key_row_reads_its_one_key_or_is_an_error_naming_its_line,
    zut_answers_dash_names_no_answer,
    zut_malformed_rows_are_errors_naming_their_line,
    zut_a_normalise_row_starting_backslash_x_is_refused_naming_its_line,
}
