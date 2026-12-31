// codechi:test zut
use std::path::PathBuf;

use super::own_generation_record::own_generation_record;
use ::store::identity::{IdentityRecord, OwnGeneration, OwnGenerationInputs};
use ::store::layer_file::LayerBelow;
use ::store::registry::{GraphRecord, OwnLayerKey, StoreState};

fn graph(graph_id: i64, identity: &str, commit: &str, scope_digest: &str) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id,
        identity: Some(identity.into()),
        repository: "/repo/.git".into(),
        commit: commit.into(),
        parent: None,
        scope_digest: scope_digest.into(),
        file: PathBuf::from("/state/graphs/graph.db"),
        search_index_file: PathBuf::from("/state/graphs/graph.search.db"),
        state: StoreState::Published,
        branches: Vec::new(),
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn below(depth: u32, identity: &str, commit: &str, scope_digest: &str) -> LayerBelow {
    LayerBelow { depth, identity: identity.into(), commit: commit.into(), scope_digest: scope_digest.into() }
}

#[test]
fn own_generation_record_names_the_generation_and_each_pin_nearest_first_from_depth_one() {
    let zone = graph(2, "zone-id", "zone-commit", "zone-scope");
    let main = graph(1, "main-id", "main-commit", "main-scope");
    let rows = [
        ("one pin", 1, None, vec![("main-id", &main)], vec![below(1, "main-id", "main-commit", "main-scope")]),
        (
            "two pins of a sparse folder",
            7,
            Some(vec!["/inside/".to_string()]),
            vec![("zone-id", &zone), ("main-id", &main)],
            vec![
                below(1, "zone-id", "zone-commit", "zone-scope"),
                below(2, "main-id", "main-commit", "main-scope"),
            ],
        ),
    ];
    for (name, generation, sparse_membership, pins, layers_below) in rows {
        let inputs = OwnGenerationInputs {
            scope_digest: "own-scope".into(),
            outside_inputs_digest: "outside".into(),
            sparse_membership: sparse_membership.clone(),
        };
        let key = OwnLayerKey { folder: "/work/request".into(), index_folder: ".ccting".into() };
        assert_eq!(
            own_generation_record(&key, generation, inputs, &pins),
            IdentityRecord::Own {
                generation: OwnGeneration {
                    folder: "/work/request".into(),
                    index_folder: ".ccting".into(),
                    generation,
                },
                inputs: OwnGenerationInputs {
                    scope_digest: "own-scope".into(),
                    outside_inputs_digest: "outside".into(),
                    sparse_membership,
                },
                layers_below,
            },
            "{name}"
        );
    }
}
