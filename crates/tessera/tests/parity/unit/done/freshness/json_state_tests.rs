// codechi:test zut
use crate::done::freshness::{json_state, IndexLayer, NamedState};

fn layer(revision: Option<&str>, writes: u64) -> IndexLayer {
    IndexLayer { revision: revision.map(str::to_string), writes }
}

#[test]
fn zut_json_state() {
    for (case, stdout, expected) in [
        (
            "spec: indexState, no staleFiles",
            "{\n  \"callers\": [],\n  \"indexState\": [\n    {\"folder\": \"/r\", \"revision\": \"1111111\", \"writes\": 2}\n  ]\n}",
            Ok(NamedState { layers: vec![layer(Some("1111111"), 2)], stale: vec![], line: 3, incomplete: false, unsettled: false }),
        ),
        (
            "spec: a layer with no revision is null; staleFiles after indexState",
            "{\n  \"indexState\": [\n    {\"folder\": \"/wt\", \"revision\": null, \"writes\": 0},\n    {\"folder\": \"/base\", \"revision\": \"2222222\", \"writes\": 5}\n  ],\n  \"staleFiles\": [\"a.rs\"]\n}",
            Ok(NamedState {
                layers: vec![layer(None, 0), layer(Some("2222222"), 5)],
                stale: vec!["a.rs".into()],
                line: 2,
                incomplete: false,
                unsettled: false,
            }),
        ),
        (
            "spec: guidance with completeness incomplete-index",
            "{\"message\": \"m\", \"completeness\": {\"complete\": false, \"reasons\": [{\"kind\": \"incomplete-index\", \"detail\": \"the index's last build or sync did not finish, and a sync is finishing it\"}]}, \"indexState\": [{\"folder\": \"/r\", \"revision\": null, \"writes\": 0}]}",
            Ok(NamedState { layers: vec![layer(None, 0)], stale: vec![], line: 1, incomplete: true, unsettled: false }),
        ),
        (
            "an unsettled read",
            "{\"completeness\": {\"complete\": false, \"reasons\": [{\"kind\": \"cut-short\", \"detail\": \"cut short by the index changing during all 3 reads\"}]}, \"indexState\": [{\"folder\": \"/r\", \"revision\": \"1111111\", \"writes\": 3}]}",
            Ok(NamedState { layers: vec![layer(Some("1111111"), 3)], stale: vec![], line: 1, incomplete: false, unsettled: true }),
        ),
        ("an array answer", "[\n  {\"name\": \"a\"}\n]", Err("the JSON answer is not an object")),
        ("no indexState", "{\"callers\": []}", Err("no `indexState` array")),
        ("an empty indexState", "{\"indexState\": []}", Err("`indexState` is empty")),
        (
            "spec: staleFiles left out when empty",
            "{\"indexState\": [{\"folder\": \"/r\", \"revision\": null, \"writes\": 0}], \"staleFiles\": []}",
            Err("`staleFiles` is empty"),
        ),
        (
            "staleFiles before indexState",
            "{\"staleFiles\": [\"a.rs\"], \"indexState\": [{\"folder\": \"/r\", \"revision\": null, \"writes\": 0}]}",
            Err("`staleFiles` comes before `indexState`"),
        ),
        (
            "writes not a count",
            "{\"indexState\": [{\"folder\": \"/r\", \"revision\": null, \"writes\": \"1\"}]}",
            Err("an `indexState` entry's `writes` is not a count"),
        ),
    ] {
        let got = json_state(stdout);
        match expected {
            Ok(expected) => assert_eq!(got, Ok(expected), "{case}"),
            Err(words) => {
                let why = got.expect_err(case);
                assert!(why.starts_with(words), "{case}: {why}");
            }
        }
    }
}
