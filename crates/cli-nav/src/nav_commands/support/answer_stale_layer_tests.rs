use super::answer_stale_layer;
use ::store::StateRead;
use ::tool_support::handlers::OneStateAnswer;

#[test]
fn answer_stale_layer_keeps_the_renderers_kind() {
    use ::cli_support::Answered;
    use ::server_core::protocol::AnswerKind;
    use ::store::{IndexCompletion, LayerId, LayerState, StoreError};
    use ::tool_support::handlers::stale_layer_answer;

    let states = || {
        [("/wt/.ccting/ccting.db", "top", 3), ("/main/.ccting/ccting.db", "base", 7)]
            .into_iter()
            .map(|(path, revision, writes)| LayerState {
                layer: LayerId::new(path),
                recorded_revision: Some(revision.into()),
                writes,
                completion: IndexCompletion::Complete,
            })
            .collect()
    };
    let stale = || Some(stale_layer_answer(&LayerId::new("/wt/.ccting/ccting.db"), states(), false));
    let guidance = Answered { exit_code: 0, kind: AnswerKind::StaleLayerGuidance };
    let message = "The index layer for /wt is being brought up to date over its base's new revision base, \
                   so it has no answer yet: call again shortly.";
    let text = format!("{message}\n\nIndex: top write 3\nIndex: base write 7\n");
    let json = format!(r#"{{
  "message": "{message}",
  "indexState": [
    {{
      "folder": "/wt",
      "revision": "top",
      "writes": 3
    }},
    {{
      "folder": "/main",
      "revision": "base",
      "writes": 7
    }}
  ]
}}
"#);
    let ordinary = StateRead::Read {
        value: OneStateAnswer::Answer { body: "x".into(), tail: String::new(), completeness: None, used: vec![] },
        states: states(),
    };
    let mut unfinished: Vec<LayerState> = states();
    unfinished[0].completion = IndexCompletion::Incomplete;
    let pending = stale_layer_answer(&LayerId::new("/wt/.ccting/ccting.db"), unfinished, false);
    let pending_text = format!("{message}\n\nMay be missing edges: the index's last build or sync did not finish, \
        and a sync is finishing it: 166,980 references wait for resolution\nIndex: top write 3\nIndex: base write 7\n");
    for (name, read, waiting, json, expected, bytes) in [
        ("text", stale(), 0, false, Ok(guidance), text.as_str()),
        ("json", stale(), 0, true, Ok(guidance), json.as_str()),
        ("waiting", Some(pending), 166_980, false, Ok(guidance), pending_text.as_str()),
        ("ordinary", Some(ordinary), 0, false, Ok(Answered::from(0)), "x\n\nIndex: top write 3\nIndex: base write 7\n"),
        ("missing", None, 0, false, Err("no index at missing".into()), ""),
    ] {
        let mut out = Vec::new();
        let error = StoreError::NoIndex { path: "missing".into() };
        assert_eq!(answer_stale_layer(read, waiting, json, &error, &mut out), expected, "{name}");
        assert_eq!(out, bytes.as_bytes(), "{name}");
    }
}
