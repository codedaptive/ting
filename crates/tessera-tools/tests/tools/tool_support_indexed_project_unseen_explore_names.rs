use search_api::NameRead;
use ::tool_support_project::test_project::{node, TestProject};
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

fn with_text(id: &str, name: &str, docstring: &str) -> Node {
    Node {
        name: name.into(),
        docstring: Some(docstring.into()),
        ..node(id, NodeKind::Function, "src/a.rs", Language::Rust)
    }
}

fn rit_a_name_the_catalog_holds_in_any_case_is_never_unseen() {
    let dir = TestProject::with_rows(
        "unseen-exact",
        &[node("ParseConfig", NodeKind::Function, "src/a.rs", Language::Rust)],
        &[],
        &[],
        true,
    );
    let names = ["parseconfig".to_string(), "Module::PARSECONFIG".to_string()];
    assert!(dir.open().unseen_explore_names(&names).unwrap().is_empty());
}

fn rit_a_word_in_a_docstring_is_evidence_against_absence() {
    let dir = TestProject::with_rows(
        "unseen-docstring",
        &[with_text("f1", "render", "frobnicate the widget")],
        &[],
        &[],
        true,
    );
    let names = ["frobnicate".to_string()];
    assert!(dir.open().unseen_explore_names(&names).unwrap().is_empty());
}

fn rit_a_member_with_no_name_or_word_evidence_is_unseen_under_its_input_form() {
    let dir = TestProject::with_rows(
        "unseen-absent",
        &[with_text("f1", "render", "loads the file")],
        &[],
        &[],
        true,
    );
    let names = ["src/lib.rs::zqvanish".to_string(), "Widget.zqvanish".to_string()];
    assert_eq!(dir.open().unseen_explore_names(&names).unwrap(), names.to_vec());
}

fn rit_without_a_sidecar_nothing_is_claimed_absent() {
    let dir = TestProject::with_rows(
        "unseen-no-sidecar",
        &[with_text("f1", "render", "")],
        &[],
        &[],
        false,
    );
    let names = ["zqvanish".to_string()];
    assert!(dir.open().unseen_explore_names(&names).unwrap().is_empty());
}

fn rit_only_sixteen_distinct_names_of_at_most_128_units_are_checked() {
    let dir = TestProject::with_rows(
        "unseen-bounds",
        &[with_text("f1", "render", "")],
        &[],
        &[],
        true,
    );
    let mut names = vec!["x".repeat(129)];
    names.extend((0..20).map(|i| format!("zqa{i:02}")));
    let expected: Vec<String> = (0..16).map(|i| format!("zqa{i:02}")).collect();
    assert_eq!(dir.open().unseen_explore_names(&names).unwrap(), expected);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_a_name_the_catalog_holds_in_any_case_is_never_unseen,
        rit_a_word_in_a_docstring_is_evidence_against_absence,
        rit_a_member_with_no_name_or_word_evidence_is_unseen_under_its_input_form,
        rit_without_a_sidecar_nothing_is_claimed_absent,
        rit_only_sixteen_distinct_names_of_at_most_128_units_are_checked,
    );
}
