use super::done_xiu_support::answers;
use crate::done::xiu::orphaned_by_answer;

fn zut_orphaned_by_answer() {
    let mut failed = Vec::new();
    for (case, answer, ok) in [
        ("spec shape", r#"{"ids":["src/other.rs::wrap"],"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","file":"src/other.rs","start_line":5,"end_line":7}],"files":[],"completeness":{"complete":false,"reasons":[]}}"#, true),
        ("bare string", r#"{"orphaned":["src/other.rs::helper"]}"#, false),
        ("another key", r#"{"would_orphan":[{"id":"src/other.rs::helper"}]}"#, false),
        ("input echoed", r#"{"ids":["src/other.rs::wrap"],"orphaned":[]}"#, false),
        ("input orphaned", r#"{"ids":["src/other.rs::wrap"],"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","file":"src/other.rs","start_line":5,"end_line":7},{"id":"src/other.rs::wrap"}]}"#, false),
        // Only orphaned is graded; an input ID in another key is not an orphan.
        ("input elsewhere", r#"{"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","file":"src/other.rs","start_line":5,"end_line":7}],"deleted":["src/other.rs::wrap"]}"#, true),
        ("missing name", r#"{"orphaned":[{"id":"src/other.rs::helper","kind":"function","file":"src/other.rs","start_line":5,"end_line":7}]}"#, false),
        ("missing kind", r#"{"orphaned":[{"id":"src/other.rs::helper","name":"helper","file":"src/other.rs","start_line":5,"end_line":7}]}"#, false),
        ("missing file", r#"{"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","start_line":5,"end_line":7}]}"#, false),
        ("missing start_line", r#"{"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","file":"src/other.rs","end_line":7}]}"#, false),
        ("missing end_line", r#"{"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","file":"src/other.rs","start_line":5}]}"#, false),
        ("string start_line", r#"{"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","file":"src/other.rs","start_line":"5","end_line":7}]}"#, false),
        ("nothing orphaned", r#"{"orphaned":[]}"#, false),
        ("not an array", r#"{"orphaned":{"id":"src/other.rs::helper"}}"#, false),
    ] {
        if std::panic::catch_unwind(|| {
            let set = answers(&[], &[("b3", answer)], &[]);
            let result = orphaned_by_answer(&set);
            assert_eq!(result.is_ok(), ok, "{case}: {result:?}");
            if ok { assert_eq!(result.unwrap(), "src/other.rs::helper orphaned", "{case}"); }
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

case_table! {
    zut_orphaned_by_answer,
}
