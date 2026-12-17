// codechi:test rit
//! A navigation command's answer to a read that never settled (SPEC-ting-server rules 54 and
//! 56): the `cut-short` completeness, `incomplete-index` added when the last states seen show a
//! layer not complete, and those states.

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
        }]
    };
    let detail = "cut short by the index changing during all 3 reads";
    let complete = IndexCompletion::Complete;
    let rows = [
        (complete, false, format!("May be missing edges: {detail}\nIndex: abc write 3\n")),
        (
            complete,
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
            true,
            format!(
                "{{\n  \"completeness\": {{\n    \"complete\": false,\n    \"reasons\": [\n      \
                 {{\n        \"kind\": \"cut-short\",\n        \"detail\": \"{detail}\"\n      \
                 }},\n      {{\n        \"kind\": \"incomplete-index\",\n        \"detail\": \
                 \"the index's last build or sync did not finish\"\n      }}\n    ]\n  }},\n  \
                 \"indexState\": [\n    {{\n      \"folder\": \"/repo\",\n\
                 \x20     \"revision\": \"abc\",\n      \"writes\": 3\n    }}\n  ]\n}}\n"
            ),
        ),
    ];
    for (completion, json, expected) in rows {
        let mut out = Vec::new();
        let row = format!("{completion:?}, json: {json}");
        assert_eq!(unsettled_answer(&states(completion), json, &mut out), Ok(0), "{row}");
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{row}");
    }
}
