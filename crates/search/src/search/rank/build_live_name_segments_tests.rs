// codechi:test rit
use std::collections::BTreeMap;

use super::build_live_name_segments::build_live_name_segments;
use super::rank_fixture::{catalog, node, of_kind};
use ::shared::Node;
use ::shared::NodeKind;

fn segments(nodes: &[Node]) -> BTreeMap<String, Vec<String>> {
    build_live_name_segments(&catalog(nodes).rows)
}

#[test]
fn each_segment_lists_the_distinct_names_that_carry_it_in_name_order() {
    let map = segments(&[
        node("1", "ParseConfig", "a.rs"),
        node("2", "ParseConfig", "b.rs"),
        node("3", "LoadConfig", "a.rs"),
    ]);
    assert_eq!(
        map.keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["config", "load", "parse"]
    );
    assert_eq!(map["config"], vec!["LoadConfig", "ParseConfig"]);
    assert_eq!(map["parse"], vec!["ParseConfig"]);
    assert_eq!(map["load"], vec!["LoadConfig"]);
}

#[test]
fn file_and_import_names_are_not_segment_sources() {
    let map = segments(&[
        of_kind(NodeKind::File, node("1", "readme_guide", "readme.md")),
        of_kind(NodeKind::Import, node("2", "importedThing", "a.rs")),
        node("3", "RenderView", "v.rs"),
    ]);
    assert_eq!(
        map.keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["render", "view"]
    );
}

#[test]
fn single_letter_segments_are_dropped_and_digits_stay_glued_to_their_word() {
    let map = segments(&[node("1", "a_b_x9", "f.rs")]);
    assert_eq!(
        map.keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["x9"]
    );
}
