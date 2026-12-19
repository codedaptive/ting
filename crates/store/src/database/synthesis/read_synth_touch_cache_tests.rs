// codechi:test zit
mod integration {
    use std::collections::HashSet;

    use serde_json::json;
    use shared::EdgeKind;

    use super::super::read_synth_touch_cache::read_synth_touch_cache;
    use crate::database::test_store::{edge, writer};
    use crate::StoreBatch;

    #[test]
    fn zit_collects_endpoints_and_sorted_distinct_string_sites() {
        let (_dir, store) = writer("synth-touch-sites");
        let edges = [(1, json!("z:2")), (2, json!("a:1")), (3, json!("z:2")), (4, json!(12))].map(|(line, site)| {
            let mut value = edge("from", "to", EdgeKind::Calls, Some(line));
            value.metadata = json!({"synthesizedBy":"callback", "registeredAt":site}).as_object().cloned();
            value
        });
        store.write_batch(&StoreBatch { edges: &edges, ..Default::default() }).unwrap();
        let cache = read_synth_touch_cache(store.rows().as_ref()).unwrap();
        assert_eq!(cache.endpoints, HashSet::from(["from".into(), "to".into()]));
        assert_eq!(cache.registered_sites, ["a:1", "z:2"]);
    }
}
