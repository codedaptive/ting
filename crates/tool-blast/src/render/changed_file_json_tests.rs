// codechi:test rit
use super::changed_file_json::changed_file_json;
use crate::test_support::changed;
use tool_support::queries_shared::{ChangeStatus, Hunk, HunkLine, LineRange};

#[test]
fn a_rename_prints_old_path_after_status() {
    let mut f = changed("b.rs");
    f.status = ChangeStatus::Renamed;
    f.old_path = Some("a.rs".into());
    assert_eq!(
        changed_file_json(&f).to_string(),
        r#"{"path":"b.rs","status":"renamed","oldPath":"a.rs","ranges":[],"hunks":[]}"#
    );
}

#[test]
fn ranges_and_hunks_carry_deletion_only_when_set_and_lines_without_text() {
    let mut f = changed("a.rs");
    f.ranges_unread = true;
    let gap = LineRange {
        start: 0,
        end: 0,
        deletion: true,
    };
    let edit = LineRange {
        start: 3,
        end: 3,
        deletion: false,
    };
    f.ranges = vec![gap, edit];
    f.hunks = vec![
        Hunk {
            range: gap,
            lines: vec![HunkLine {
                n: None,
                sign: '-',
                text: "old".into(),
            }],
            dropped: 2,
            shape: None,
        },
        Hunk {
            range: edit,
            lines: vec![HunkLine {
                n: Some(3),
                sign: '+',
                text: "new".into(),
            }],
            dropped: 0,
            shape: None,
        },
    ];
    assert_eq!(
        changed_file_json(&f).to_string(),
        r#"{"path":"a.rs","status":"modified","ranges":[{"start":0,"end":0,"deletion":true},{"start":3,"end":3}],"hunks":[{"start":0,"end":0,"deletion":true,"lines":[{"n":null,"sign":"-"}],"dropped":2},{"start":3,"end":3,"lines":[{"n":3,"sign":"+"}],"dropped":0}]}"#
    );
}
