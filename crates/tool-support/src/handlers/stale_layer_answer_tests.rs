// codechi:test rit
use ::server_core::protocol::{AnswerKind, ToolResult};
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

use super::*;
use crate::handlers::{one_state_json, one_state_text};

fn state(path: &str, revision: Option<&str>, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new(path),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion: IndexCompletion::Complete,
        origin: None,
    }
}

fn two_layers(base_revision: Option<&str>) -> Vec<LayerState> {
    vec![state("/wt/.ccting/ccting.db", Some("top"), 3), state("/main/.ccting/ccting.db", base_revision, 7)]
}

fn three_layers() -> Vec<LayerState> {
    vec![
        state("/wt/.ccting/ccting.db", Some("top"), 3),
        state("/mid/.ccting/ccting.db", Some("middle"), 5),
        state("/main/.ccting/ccting.db", Some("base"), 7),
    ]
}

const TOP: &str = "/wt/.ccting/ccting.db";

const GUIDANCE: &str = "The index layer for /wt is being brought up to date over its base's new revision base, so it \
                        has no answer yet: call again shortly.";

const NO_REVISION_GUIDANCE: &str = "The index layer for /wt is being brought up to date over its base's new revision, \
                                    so it has no answer yet: call again shortly.";

const INDEX_STATE: &str = r#"  "indexState": [
    {
      "folder": "/wt",
      "revision": "top",
      "writes": 3
    },
    {
      "folder": "/main",
      "revision": "base",
      "writes": 7
    }
  ]"#;

#[test]
fn stale_layer_answer_is_the_catch_up_guidance_with_the_stacks_state() {
    type Render = fn(StateRead<OneStateAnswer>, &[String]) -> ToolResult;
    let rows: [(&str, &str, Vec<LayerState>, bool, Render, String); 8] = [
        (
            "judged text",
            TOP,
            two_layers(Some("base")),
            true,
            one_state_text,
            format!(
                "{GUIDANCE}\n\nMay be missing edges: query not run: the index layer for /wt is being brought up to \
                 date over its base's new revision base\nIndex: top write 3\nIndex: base write 7"
            ),
        ),
        (
            "unjudged text",
            TOP,
            two_layers(Some("base")),
            false,
            one_state_text,
            format!("{GUIDANCE}\n\nIndex: top write 3\nIndex: base write 7"),
        ),
        (
            "judged json",
            TOP,
            two_layers(Some("base")),
            true,
            one_state_json,
            format!(
                "{{\n  \"message\": \"{GUIDANCE}\",\n  \"completeness\": {{\n    \"complete\": false,\n    \
                 \"reasons\": [\n      {{\n        \"kind\": \"not-run\",\n        \"detail\": \"query not run: the \
                 index layer for /wt is being brought up to date over its base's new revision base\"\n      }}\n    \
                 ]\n  }},\n{INDEX_STATE}\n}}"
            ),
        ),
        (
            "unjudged json",
            TOP,
            two_layers(Some("base")),
            false,
            one_state_json,
            format!("{{\n  \"message\": \"{GUIDANCE}\",\n{INDEX_STATE}\n}}"),
        ),
        (
            "judged text, base with no revision",
            TOP,
            two_layers(None),
            true,
            one_state_text,
            format!(
                "{NO_REVISION_GUIDANCE}\n\nMay be missing edges: query not run: the index layer for /wt is being \
                 brought up to date over its base's new revision\nIndex: top write 3\nIndex: no revision write 7"
            ),
        ),
        (
            "unjudged text, base with an empty revision",
            TOP,
            two_layers(Some("")),
            false,
            one_state_text,
            format!("{NO_REVISION_GUIDANCE}\n\nIndex: top write 3\nIndex: no revision write 7"),
        ),
        (
            "judged text, three layers, middle behind",
            "/mid/.ccting/ccting.db",
            three_layers(),
            true,
            one_state_text,
            "The index layer for /mid is being brought up to date over its base's new revision base, so it has no \
             answer yet: call again shortly.\n\nMay be missing edges: query not run: the index layer for /mid is \
             being brought up to date over its base's new revision base\nIndex: top write 3\nIndex: middle write \
             5\nIndex: base write 7"
                .to_string(),
        ),
        (
            "unjudged text, three layers, top behind",
            TOP,
            three_layers(),
            false,
            one_state_text,
            "The index layer for /wt is being brought up to date over its base's new revision middle, so it has no \
             answer yet: call again shortly.\n\nIndex: top write 3\nIndex: middle write 5\nIndex: base write 7"
                .to_string(),
        ),
    ];
    for (name, behind, states, judged, render, expected) in rows {
        let answer = render(stale_layer_answer(&LayerId::new(behind), states, judged), &[]);
        assert_eq!(answer.content[0].text, expected, "{name}");
        assert_eq!(answer.kind, AnswerKind::StaleLayerGuidance, "{name}");
    }
}
