use super::{admissions, lexically_inside, PathAdmission, RefusalReason, ScopeVerdict};

#[test]
fn each_input_keeps_its_position_and_takes_the_next_contained_verdict() {
    let inside = [
        None,
        Some("in.rs"),
        Some("logo.png"),
        None,
        Some("ignored.rs"),
        Some("left_out.rs"),
        Some("unread.rs"),
        Some("in.rs"),
        None,
    ];
    let verdicts = vec![
        ScopeVerdict::InScope,
        ScopeVerdict::NotIndexable,
        ScopeVerdict::Ignored,
        ScopeVerdict::LeftOut,
        ScopeVerdict::SparseUnread,
        ScopeVerdict::InScope,
    ];
    assert_eq!(
        admissions(inside.map(|normal| normal.map(String::from)).to_vec(), verdicts),
        [
            PathAdmission::Refused(RefusalReason::OutsideRoot),
            PathAdmission::Admitted("in.rs".into()),
            PathAdmission::Refused(RefusalReason::NotIndexable),
            PathAdmission::Refused(RefusalReason::OutsideRoot),
            PathAdmission::Refused(RefusalReason::Ignored),
            PathAdmission::Refused(RefusalReason::Ignored),
            PathAdmission::Undecided(ScopeVerdict::SparseUnread),
            PathAdmission::Admitted("in.rs".into()),
            PathAdmission::Refused(RefusalReason::OutsideRoot),
        ]
    );
}

#[test]
fn lexical_containment_normalizes_current_dirs_and_rejects_absolute_and_parent_components() {
    let rows = [
        ("./src/./a.rs", Some("src/a.rs")),
        ("/abs/a.rs", None),
        ("../a.rs", None),
        ("src/../a.rs", None),
        ("src/../../a.rs", None),
        ("./src/../a.rs", None),
    ];
    for (path, normal) in rows {
        assert_eq!(lexically_inside(path).as_deref(), normal, "{path}");
    }
}
