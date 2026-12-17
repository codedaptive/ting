use crate::fixture::catalog;
use search_rows::node;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

#[test]
fn equal_coverage_is_ordered_by_length_then_name() {
    // Fork queries.ts:1192 and index.ts:2762.
    let cat = catalog(&[
        node("1", "ParseConfig", "a.rs"),
        node("2", "ConfigParse", "a.rs"),
        node("3", "ParseOrConfig", "a.rs"),
    ]);
    assert_eq!(
        cat.segment_seed_names(&words(&["parse", "config"])),
        vec!["ConfigParse", "ParseConfig", "ParseOrConfig"]
    );
}

#[test]
fn a_single_rare_word_seeds_names_shortest_first() {
    // Fork queries.ts:1232 and index.ts:2734-2762.
    let cat = catalog(&[
        node("1", "WidgetRenderer", "a.rs"),
        node("2", "WidgetFactory", "a.rs"),
    ]);
    assert_eq!(
        cat.segment_seed_names(&words(&["widget"])),
        vec!["WidgetFactory", "WidgetRenderer"]
    );
}

#[test]
fn a_rare_word_held_by_one_name_seeds_nothing() {
    // Fork queries.ts:1210 and index.ts:2734.
    let cat = catalog(&[node("1", "GadgetBox", "a.rs")]);
    assert!(cat.segment_seed_names(&words(&["gadget"])).is_empty());
}

#[test]
fn a_rare_word_skips_single_segment_names() {
    // Fork index.ts:2746.
    let cat = catalog(&[
        node("1", "Widget", "a.rs"),
        node("2", "WidgetCache", "a.rs"),
    ]);
    assert_eq!(
        cat.segment_seed_names(&words(&["widget"])),
        vec!["WidgetCache"]
    );
}

#[test]
fn multi_word_and_rare_word_seeds_have_different_caps() {
    let nodes: Vec<_> = ('a'..='z')
        .map(|c| node(&c.to_string(), &format!("WidgetConfigA{c}"), "a.rs"))
        .collect();
    let at = catalog(&nodes[..25]);
    assert_eq!(at.segment_seed_names(&words(&["widget"])).len(), 12);
    let over = catalog(&nodes);
    assert!(over.segment_seed_names(&words(&["widget"])).is_empty());
    assert_eq!(
        over.segment_seed_names(&words(&["widget", "config"])).len(),
        24
    );
}

#[test]
fn a_refresh_keeps_stale_seeds_but_only_live_names_consume_the_diagnostic_limit() {
    use search_catalog::NodeCatalog;
    use graph_api::FileWrites;
    use graph_data::StoreBatch;
    let store = graph_memory::MemoryGraph::default();
    let vocabulary = search_fixture::Vocabulary::default();
    let nodes = [
        node("a", "WidgetBox", "gone.rs"),
        node("b", "WidgetFactory", "live.rs"),
    ];
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &[],
            files: &[],
            references: &[],
        })
        .unwrap();
    vocabulary.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
    let mut cat = NodeCatalog::default();
    let query = words(&["widget"]);
    cat.refresh(&store, &vocabulary).unwrap();
    assert_eq!(cat.segment_candidate_names(&query, 1), ["WidgetBox"]);
    store.delete_file_rows("gone.rs").unwrap();
    cat.refresh(&store, &vocabulary).unwrap();
    assert_eq!(
        cat.segment_seed_names(&query),
        ["WidgetBox", "WidgetFactory"]
    );
    assert_eq!(cat.segment_candidate_names(&query, 1), ["WidgetFactory"]);
}
