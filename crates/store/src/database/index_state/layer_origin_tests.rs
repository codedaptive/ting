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

fn graph(identity: &str, branch: Option<&str>) -> LayerOrigin {
    LayerOrigin::Graph {
        branch: branch.map(String::from),
        identity: identity.into(),
    }
}

#[test]
fn zut_layer_origin_own() {
    let own = own_record();
    let rows: [(&str, Option<&RecordedIdentity>, Option<LayerOrigin>, Option<LayerOrigin>); 3] = [
        (
            "own record, no previous",
            Some(&own),
            None,
            Some(LayerOrigin::Own { generation: 7 }),
        ),
        (
            "own record drops a previous graph",
            Some(&own),
            Some(graph("aaaa", Some("main"))),
            Some(LayerOrigin::Own { generation: 7 }),
        ),
        (
            "no record ignores a previous own",
            None,
            Some(LayerOrigin::Own { generation: 7 }),
            None,
        ),
    ];
    for (case, record, previous, expected) in rows {
        assert_eq!(LayerOrigin::recorded(record, previous), expected, "{case}");
    }
}

#[test]
fn zut_layer_origin_graph() {
    let record = graph_record();
    let rows: [(&str, Option<&RecordedIdentity>, Option<LayerOrigin>, Option<LayerOrigin>); 5] = [
        (
            "graph record, no previous",
            Some(&record),
            None,
            Some(graph("aaaa", None)),
        ),
        (
            "previous graph of the same identity keeps its branch",
            Some(&record),
            Some(graph("aaaa", Some("main"))),
            Some(graph("aaaa", Some("main"))),
        ),
        (
            "previous graph of another identity drops its branch",
            Some(&record),
            Some(graph("bbbb", Some("main"))),
            Some(graph("aaaa", None)),
        ),
        (
            "previous own gives no branch",
            Some(&record),
            Some(LayerOrigin::Own { generation: 7 }),
            Some(graph("aaaa", None)),
        ),
        (
            "no record ignores a previous graph",
            None,
            Some(graph("aaaa", Some("main"))),
            None,
        ),
    ];
    for (case, record, previous, expected) in rows {
        assert_eq!(LayerOrigin::recorded(record, previous), expected, "{case}");
    }
}
