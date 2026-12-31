// codechi:test rit

use super::unsettled_answer;
use ::store::{IndexCompletion, LayerId, LayerState};

#[test]
fn zut_unsettled_answer() {
    let states = |completion| {
        [LayerState {
            layer: LayerId::new("/repo/.ccting/ccting.db"),
            recorded_revision: Some("abc".into()),
            writes: 3,
            completion,
            origin: None,
        }]
    };
    let detail = "cut short by the index changing during all 3 reads";
    let complete = IndexCompletion::Complete;
    let rows = [
        (complete, 0, false, format!("May be missing edges: {detail}\nIndex: abc write 3\n")),
        (
            complete,
            0,
            true,
            format!(
                "{{\n  \"completeness\": {{\n    \"complete\": false,\n    \"reasons\": [\n      \
                 {{\n        \"kind\": \"cut-short\",\n        \"detail\": \"{detail}\"\n      \
                 }}\n    ]\n  }},\n  \"indexState\": [\n    {{\n      \"folder\": \"/repo\",\n\
                 \x20     \"revision\": \"abc\",\n      \"writes\": 3\n    }}\n  ]\n}}\n"
            ),
        ),
        (
            IndexCompletion::Incomplete,
            0,
            true,
            format!(
                "{{\n  \"completeness\": {{\n    \"complete\": false,\n    \"reasons\": [\n      \
                 {{\n        \"kind\": \"cut-short\",\n        \"detail\": \"{detail}\"\n      \
                 }},\n      {{\n        \"kind\": \"incomplete-index\",\n        \"detail\": \
                 \"the index's last build or sync did not finish in /repo, and a sync is finishing it\"\n      }}\n    ]\n  }},\n  \
                 \"indexState\": [\n    {{\n      \"folder\": \"/repo\",\n\
                 \x20     \"revision\": \"abc\",\n      \"writes\": 3\n    }}\n  ]\n}}\n"
            ),
        ),
        (
            IndexCompletion::Incomplete,
            1,
            false,
            format!("May be missing edges: {detail}; the index's last build or sync did not finish in /repo, \
                and a sync is finishing it: 1 reference waits for resolution\nIndex: abc write 3\n"),
        ),
    ];
    for (completion, waiting, json, expected) in rows {
        let mut out = Vec::new();
        let row = format!("{completion:?}, json: {json}");
        assert_eq!(unsettled_answer(&states(completion), waiting, json, &mut out), Ok(0), "{row}");
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{row}");
    }
}
