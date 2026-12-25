// codechi:test zut

use super::layer_origin::LayerOrigin;
use crate::identity::{GraphIdentityFields, OwnGeneration, OwnGenerationInputs, RecordedIdentity};

fn own_record() -> RecordedIdentity {
    RecordedIdentity::Own {
        generation: OwnGeneration {
            folder: "/work/repo".into(),
            index_folder: "/work/repo/.ccting".into(),
            generation: 7,
        },
        inputs: OwnGenerationInputs {
            scope_digest: "scope".into(),
            outside_inputs_digest: "outside".into(),
            sparse_membership: None,
        },
    }
}

fn graph_record() -> RecordedIdentity {
    RecordedIdentity::Graph {
        identity: "aaaa".into(),
        fields: GraphIdentityFields {
            store_format: 15,
            extraction_version: 1,
            repository: "repo".into(),
            commit: "c0ffee".into(),
            scope_digest: "scope".into(),
            parent: None,
            outside_inputs_digest: "outside".into(),
        },
    }
}

#[test]
fn zut_layer_origin_own() {
    let own = own_record();
    let rows: [(&str, Option<&RecordedIdentity>, Option<LayerOrigin>); 2] = [
        (
            "own record",
            Some(&own),
            Some(LayerOrigin::Own { generation: 7 }),
        ),
        ("no record", None, None),
    ];
    for (case, record, expected) in rows {
        assert_eq!(LayerOrigin::recorded(record), expected, "{case}");
    }
}

#[test]
fn zut_layer_origin_graph() {
    let graph = graph_record();
    let rows: [(&str, Option<&RecordedIdentity>, Option<LayerOrigin>); 2] = [
        ("a generic open never builds Graph", Some(&graph), None),
        ("no record", None, None),
    ];
    for (case, record, expected) in rows {
        assert_eq!(LayerOrigin::recorded(record), expected, "{case}");
    }
}
