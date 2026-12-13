//! Reading an answer set's skip list, skipped.tsv (C3): the header and rows read as answer key and reason, comments
//! and blank lines are skipped, and a row with too few fields is refused with its line number.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::read_skipped::read_skipped;

fn read_skipped_reads_the_header_and_each_row_as_key_and_reason() {
    let got = read_skipped(
        "# tool\tquery\treason\n\
         search\tmemory-store.fresh\tnot served: --fresh\n\
         scenarios\tidle-close\tnot run (--only-queries)\n\
         index\tbuild\tcold build by the machine server, not init\n",
    )
    .unwrap();
    let want: BTreeMap<AnswerKey, String> = [
        ("search", "memory-store.fresh", "not served: --fresh"),
        ("scenarios", "idle-close", "not run (--only-queries)"),
        ("index", "build", "cold build by the machine server, not init"),
    ]
    .into_iter()
    .map(|(t, q, r)| (AnswerKey::new(t, q), r.to_string()))
    .collect();
    assert_eq!(got, want);
}

fn read_skipped_skips_blank_lines_and_comment_lines() {
    let got = read_skipped(
        "# tool\tquery\treason\n\n# a note\n   \ncallers\tinsert-entry-json\tno MCP form: -j\n\n",
    )
    .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(
        got.get(&AnswerKey::new("callers", "insert-entry-json")),
        Some(&"no MCP form: -j".to_string())
    );
}

fn read_skipped_refuses_a_row_with_too_few_fields_naming_its_line() {
    let err = read_skipped("# tool\tquery\treason\nnode\ta\tnot served: --fresh\nsearch\tb\n")
        .expect_err("a two-field row must be refused");
    assert!(err.contains("line 3"), "the error does not name line 3: {err}");
}

case_table! {
    read_skipped_reads_the_header_and_each_row_as_key_and_reason,
    read_skipped_skips_blank_lines_and_comment_lines,
    read_skipped_refuses_a_row_with_too_few_fields_naming_its_line,
}
