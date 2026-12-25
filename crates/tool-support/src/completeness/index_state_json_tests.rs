// codechi:test zut
use ::store::{IndexCompletion, LayerId, LayerOrigin, LayerState};

use super::*;

fn state(
    path: &str,
    revision: Option<&str>,
    writes: u64,
    origin: Option<LayerOrigin>,
) -> LayerState {
    LayerState {
        layer: LayerId::new(path),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion: IndexCompletion::Incomplete,
        origin,
    }
}

#[test]
fn the_index_state_array_names_each_layers_folder_revision_and_writes_top_first() {
    let rows = [
        ("no layers", vec![], "[]"),
        (
            "one layer",
            vec![state("/repo/.ccting/ccting.db", Some("abc123"), 4, None)],
            r#"[{"folder":"/repo","revision":"abc123","writes":4}]"#,
        ),
        (
            "no revision recorded",
            vec![state("/repo/.ccting/ccting.db", None, 0, None)],
            r#"[{"folder":"/repo","revision":null,"writes":0}]"#,
        ),
        (
            "empty revision",
            vec![state("/repo/.ccting/ccting.db", Some(""), 2, None)],
            r#"[{"folder":"/repo","revision":null,"writes":2}]"#,
        ),
        (
            "no grandparent",
            vec![state("/ccting.db", Some("r"), 1, None)],
            r#"[{"folder":"/","revision":"r","writes":1}]"#,
        ),
        (
            "two layers",
            vec![
                state("/wt/.ccting/ccting.db", Some("top"), 3, None),
                state("/main/.ccting/ccting.db", Some("base"), 7, None),
            ],
            r#"[{"folder":"/wt","revision":"top","writes":3},{"folder":"/main","revision":"base","writes":7}]"#,
        ),
        (
            "own layer",
            vec![state(
                "/wt/.ccting/ccting-own-3.db",
                Some("top"),
                5,
                Some(LayerOrigin::Own { generation: 3 }),
            )],
            r#"[{"folder":"/wt","revision":"top","writes":5,"generation":3}]"#,
        ),
        (
            "graph layer",
            vec![state(
                "/state/graphs/0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef.db",
                Some("c1"),
                2,
                Some(LayerOrigin::Graph {
                    branch: "feature/x".to_string(),
                    identity: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string(),
                }),
            )],
            r#"[{"folder":"feature/x","revision":"c1","writes":2,"graph":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}]"#,
        ),
        (
            "own and graph stack",
            vec![
                state(
                    "/wt/.ccting/ccting-own-3.db",
                    Some("top"),
                    5,
                    Some(LayerOrigin::Own { generation: 3 }),
                ),
                state(
                    "/state/graphs/0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef.db",
                    Some("c1"),
                    2,
                    Some(LayerOrigin::Graph {
                        branch: "feature".to_string(),
                        identity: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string(),
                    }),
                ),
                state(
                    "/state/graphs/fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210.db",
                    Some("c0"),
                    9,
                    Some(LayerOrigin::Graph {
                        branch: "main".to_string(),
                        identity: "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210".to_string(),
                    }),
                ),
            ],
            r#"[{"folder":"/wt","revision":"top","writes":5,"generation":3},{"folder":"feature","revision":"c1","writes":2,"graph":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"},{"folder":"main","revision":"c0","writes":9,"graph":"fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210"}]"#,
        ),
    ];
    for (name, states, expected) in rows {
        assert_eq!(serde_json::to_string(&index_state_json(&states)).unwrap(), expected, "{name}");
    }
}
