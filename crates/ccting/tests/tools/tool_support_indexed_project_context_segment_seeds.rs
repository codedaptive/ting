// codechi:test rit
use ::tool_support::project::test_project::{node, TestProject};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn function(name: &str) -> Node {
    node(name, NodeKind::Function, "src/a.rs", Language::Rust)
}

#[test]
fn rit_a_seed_is_a_live_name_sharing_two_query_words() {
    let dir = TestProject::with_rows(
        "seeds-live",
        &[function("ParseConfig"), function("LoadConfig"), function("RenderView")],
        &[],
        &[],
        false,
    );
    assert_eq!(
        dir.open().context_segment_seeds("parse config").unwrap(),
        vec!["ParseConfig"]
    );
}

#[test]
fn rit_a_name_held_only_by_a_file_or_an_import_is_never_a_seed() {
    let file = Node {
        kind: NodeKind::File,
        ..function("ParseConfig")
    };
    let dir = TestProject::with_rows("seeds-file-only", &[file], &[], &[], false);
    assert!(dir
        .open()
        .context_segment_seeds("parse config")
        .unwrap()
        .is_empty());
}

#[test]
fn rit_one_shared_word_is_not_enough_for_a_seed() {
    let dir = TestProject::with_rows(
        "seeds-one-word",
        &[function("LoadConfig")],
        &[],
        &[],
        false,
    );
    assert!(dir
        .open()
        .context_segment_seeds("parse config")
        .unwrap()
        .is_empty());
}
