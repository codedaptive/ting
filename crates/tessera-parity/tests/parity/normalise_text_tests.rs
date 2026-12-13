//! One case per rule the README lists under "What is normalised".
use crate::normalise_text::normalise_text;

fn norm(text: &str) -> String {
    normalise_text(text, &[])
}

fn literal_paths_become_their_tokens_longest_first() {
    let subs = vec![
        ("/w/run/repo".to_string(), "<ROOT>".to_string()),
        ("/w/run".to_string(), "<WORK>".to_string()),
    ];
    let got = normalise_text("Project: /w/run/repo\nstate: /w/run/state\n", &subs);
    assert_eq!(got, "Project: <ROOT>\nstate: <WORK>/state\n");
    let folder = [(".ccting/".to_string(), ".codegraph/".to_string())];
    let db = ::store_location::DATABASE_FILENAME;
    assert_eq!(
        normalise_text(&format!("<RUN>/repo/.ccting/{db} <RUN>/repo/xccting/a <RUN>/.ccting"), &folder),
        format!("<RUN>/repo/.codegraph/{db} <RUN>/repo/xccting/a <RUN>/.ccting\n")
    );
}

fn zut_boundary_literal_replaces_only_at_original_command_boundaries() {
    let subs = [("\\<ts ".to_string(), "codegraph ".to_string())];
    for (input, expected) in [
        ("ts sync", "codegraph sync\n"),
        ("Run ts sync", "Run codegraph sync\n"),
        ("Run `ts init -i`", "Run `codegraph init -i`\n"),
        ("Run \"ts init -i\"", "Run \"codegraph init -i\"\n"),
        ("Run 'ts sync'", "Run 'codegraph sync'\n"),
        ("(ts sync)", "(codegraph sync)\n"),
        ("Run\nts sync", "Run\ncodegraph sync\n"),
        ("Run\tts sync", "Run\tcodegraph sync\n"),
        ("ts ts sync", "codegraph codegraph sync\n"),
        ("src/app.ts x", "src/app.ts x\n"),
        ("foo.ts", "foo.ts\n"),
        ("hints ", "hints\n"),
        ("imports ", "imports\n"),
        ("counts here", "counts here\n"),
        ("codegraph_ts x", "codegraph_ts x\n"),
        ("/ts x", "/ts x\n"),
        ("a.ts sync", "a.ts sync\n"),
    ] {
        let output = normalise_text(input, &subs);
        assert_eq!(output, expected, "input: {input:?}");
        assert_eq!(normalise_text(&output, &subs), expected, "input: {input:?}");
    }
    assert_eq!(
        normalise_text("hints here", &[("ts ".into(), "codegraph ".into())]),
        "hincodegraph here\n"
    );
}

fn zut_a_bare_word_start_marker_replaces_nothing() {
    assert_eq!(
        normalise_text("ts sync", &[("\\<".into(), "codegraph ".into())]),
        "ts sync\n"
    );
}

fn iso_timestamps_become_time() {
    assert_eq!(norm("at 2026-10-31T11:29:03.123Z ok\n"), "at <TIME> ok\n");
    assert_eq!(norm("at 2026-10-31T11:29:03+01:00\n"), "at <TIME>\n");
}

fn timing_size_and_pid_json_fields_become_n() {
    let got = norm(r#"{"head":"abc","waitedMs":337,"dbSizeBytes":12,"pid":4242,"pending":0}"#);
    assert_eq!(
        got,
        "{\"head\":\"abc\",\"waitedMs\":<N>,\"dbSizeBytes\":<N>,\"pid\":<N>,\"pending\":0}\n"
    );
}

fn human_durations_after_a_time_word_become_dur() {
    assert_eq!(norm("71,913 nodes in 55.4s\n"), "71,913 nodes in <DUR>\n");
    assert_eq!(
        norm("took 12ms, waited 3 s\n"),
        "took <DUR>, waited <DUR>\n"
    );
    assert_eq!(norm("edges in 1m 1s\n"), "edges in <DUR>\n");
    assert_eq!(norm("in 2m 3.5s.\n"), "in <DUR>.\n");
    assert_eq!(norm("let timeout = 500ms\n"), "let timeout = 500ms\n");
}

fn the_database_size_line_becomes_size() {
    assert_eq!(norm("  DB Size:   263.42 MB\n"), "  DB Size:   <SIZE>\n");
    assert_eq!(
        norm("**Database size:** 263.42 MB\n"),
        "**Database size:** <SIZE>\n"
    );
}

fn pids_in_prose_become_pid() {
    assert_eq!(
        norm("server (pid 81234) up; PID=77\n"),
        "server (pid <PID>) up; PID=<PID>\n"
    );
}

fn temp_dirs_become_tmp() {
    let got =
        norm("in /var/folders/ab/xyz/T/cg-1/repo and /private/var/folders/q/T/x, /tmp/cg-9/a\n");
    assert_eq!(got, "in <TMP> and <TMP>, <TMP>\n");
}

fn ansi_codes_crlf_and_trailing_blanks_go_and_one_newline_ends_the_text() {
    assert_eq!(
        norm("\u{1b}[32mok\u{1b}[0m  \r\nnext\t\n\n\n"),
        "ok\nnext\n"
    );
}

fn empty_text_stays_empty() {
    assert_eq!(norm(""), "");
    assert_eq!(norm("\n\n"), "");
}

fn order_and_ordinary_numbers_are_kept() {
    let text = "b.swift:20\na.swift:10\nFiles:     2,853\n";
    assert_eq!(norm(text), text);
}

fn normalising_twice_changes_nothing() {
    let once = norm("2026-10-31T11:29:03Z in 1.5s pid 3 /tmp/x\n");
    assert_eq!(norm(&once), once);
}

case_table! {
    literal_paths_become_their_tokens_longest_first,
    zut_boundary_literal_replaces_only_at_original_command_boundaries,
    zut_a_bare_word_start_marker_replaces_nothing,
    iso_timestamps_become_time,
    timing_size_and_pid_json_fields_become_n,
    human_durations_after_a_time_word_become_dur,
    the_database_size_line_becomes_size,
    pids_in_prose_become_pid,
    temp_dirs_become_tmp,
    ansi_codes_crlf_and_trailing_blanks_go_and_one_newline_ends_the_text,
    empty_text_stays_empty,
    order_and_ordinary_numbers_are_kept,
    normalising_twice_changes_nothing,
}
