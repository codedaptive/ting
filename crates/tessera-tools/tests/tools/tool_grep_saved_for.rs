use ::tool_grep_index::group::saved_for;
use ::shared_model::Language;
use ::tool_grep_index::result::GrepGroup;
use ::tool_support_project::test_project::file_record;
use ::tool_support_project::test_project::TestProject;

fn group(path: &str) -> GrepGroup {
    GrepGroup {
        symbol: None,
        path: path.into(),
        in_degree: 0,
        hits: vec![],
        questionable_in_degree: None,
        stale: false,
    }
}

fn rit_saved_counts_each_existing_path_once_and_ignores_missing_rows() {
    let mut a = file_record("a.ts", Language::Typescript, 0);
    let mut b = file_record("b.ts", Language::Typescript, 0);
    a.size = 23;
    b.size = 17;
    let p = TestProject::with_rows("grep-saved", &[], &[], &[a, b], false);
    let project = p.open();
    let saved = saved_for(
        project.graph().store(),
        &[
            group("a.ts"),
            group("a.ts"),
            group("b.ts"),
            group("missing"),
        ],
    )
    .unwrap()
    .unwrap();
    assert_eq!((saved.files, saved.baseline_chars), (2, 40));
    assert!(saved_for(project.graph().store(), &[group("missing")])
        .unwrap()
        .is_none());
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_saved_counts_each_existing_path_once_and_ignores_missing_rows,
    );
}
