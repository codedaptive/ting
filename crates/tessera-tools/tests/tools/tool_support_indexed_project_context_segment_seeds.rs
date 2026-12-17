use search_api::ContextRead;
use ::tool_support_project::test_project::{node, TestProject};
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

fn function(name: &str) -> Node {
    node(name, NodeKind::Function, "src/a.rs", Language::Rust)
}

fn seeds(label: &str, nodes: &[Node], expected: &[&str]) {
    let dir = TestProject::with_rows(label, nodes, &[], &[], false);
    assert_eq!(dir.open().context_segment_seeds("parse config").unwrap(), expected);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, seeds;
        rit_a_seed_is_a_live_name_sharing_two_query_words: ("seeds-live", &[function("ParseConfig"), function("LoadConfig"), function("RenderView")], &["ParseConfig"]),
        rit_a_name_held_only_by_a_file_or_an_import_is_never_a_seed: ("seeds-file-only", &[Node { kind: NodeKind::File, ..function("ParseConfig") }], &[]),
        rit_one_shared_word_is_not_enough_for_a_seed: ("seeds-one-word", &[function("LoadConfig")], &[]),
    );
}
