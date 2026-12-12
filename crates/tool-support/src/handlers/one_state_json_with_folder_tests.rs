use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

use super::one_state_json_with_folder::one_state_json_with_folder;
use super::xiu::RevisionMove;
use super::OneStateAnswer;
use crate::completeness::unsettled_json;

fn read() -> StateRead<OneStateAnswer> {
    StateRead::Read {
        value: OneStateAnswer::Answer {
            body: "{\n  \"a\": 1\n}".to_string(),
            tail: String::new(),
            completeness: None,
            used: Vec::new(),
        },
        states: vec![LayerState {
            layer: LayerId::new("/repo/.ccting/ccting.db"),
            recorded_revision: Some("pin".to_string()),
            writes: 1,
            completion: IndexCompletion::Complete,
        }],
    }
}

const INDEX_STATE: &str = r#"  "indexState": [
    {
      "folder": "/repo",
      "revision": "pin",
      "writes": 1
    }
  ]"#;

#[test]
fn one_state_json_with_folder_puts_folder_revision_right_after_index_state() {
    let moved = |head: Option<&str>| RevisionMove { recorded: "pin".to_string(), head: head.map(str::to_string) };
    let stale_files = ",\n  \"staleFiles\": [\n    \"src/x.rs\"\n  ]";
    let rows = [
        (
            "moved with a head",
            Some(moved(Some("old"))),
            vec![],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE},\n  \"folderRevision\": \"old\"\n}}"),
        ),
        (
            "moved with no head is null",
            Some(moved(None)),
            vec![],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE},\n  \"folderRevision\": null\n}}"),
        ),
        ("no move has no key", None, vec![], format!("{{\n  \"a\": 1,\n{INDEX_STATE}\n}}")),
        (
            "staleFiles after folderRevision",
            Some(moved(Some("old"))),
            vec!["src/x.rs"],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE},\n  \"folderRevision\": \"old\"{stale_files}\n}}"),
        ),
        (
            "no move with a stale file",
            None,
            vec!["src/x.rs"],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE}{stale_files}\n}}"),
        ),
    ];
    for (name, moved, stale, expected) in rows {
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        assert_eq!(
            one_state_json_with_folder(read(), &stale, moved.as_ref(), None).content[0].text,
            expected,
            "{name}"
        );
    }
}

#[test]
fn one_state_json_with_folder_names_the_folder_on_an_unsettled_read() {
    let moved = |head: Option<&str>| Some(RevisionMove { recorded: "pin".to_string(), head: head.map(str::to_string) });
    let rows = [
        ("moved with a head", moved(Some("old")), Some(serde_json::json!("old"))),
        ("moved with no head is null", moved(None), Some(serde_json::Value::Null)),
        ("no move has no key", None, None),
    ];
    for (name, moved, folder) in rows {
        let states = match read() {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => states,
        };
        let plain = unsettled_json(&states);
        let text =
            one_state_json_with_folder(StateRead::Unsettled { states }, &[], moved.as_ref(), None).content[0]
                .text
                .clone();
        let Some(folder) = folder else {
            assert_eq!(text, plain, "{name}");
            continue;
        };
        let answer: serde_json::Value = serde_json::from_str(&text).unwrap();
        let unchanged: serde_json::Value = serde_json::from_str(&plain).unwrap();
        assert_eq!(answer["folderRevision"], folder, "{name}: {text}");
        assert_eq!(answer["completeness"], unchanged["completeness"], "{name}: {text}");
        assert_eq!(answer["indexState"], unchanged["indexState"], "{name}: {text}");
        let index_pos = text.find("\"indexState\"").unwrap();
        let folder_pos = text.find("\"folderRevision\"").unwrap();
        assert!(index_pos < folder_pos && !text[index_pos..folder_pos].contains("\n  \""), "{name}: {text}");
        assert!(text.ends_with(&format!("\"folderRevision\": {folder}\n}}")), "{name}: {text}");
    }
}

#[test]
fn counted_json_uses_the_pending_count_only_when_supplied() {
    let old = "the index's last build or sync did not finish";
    let detail = "the index's last build or sync did not finish, and a sync is finishing it";
    for (completion, pending, judged, expected) in [
        (IndexCompletion::Incomplete, None, false, Some(old.to_string())),
        (IndexCompletion::Incomplete, Some(0), false, Some(detail.to_string())),
        (IndexCompletion::Complete, Some(1), true, Some(format!("{detail}: 1 reference waits for resolution"))),
        (
            IndexCompletion::Complete, Some(166980), false,
            Some(format!("{detail}: 166,980 references wait for resolution")),
        ),
        (IndexCompletion::Complete, Some(0), false, None),
    ] {
        let value = OneStateAnswer::Answer {
            body: "{\n  \"a\": 1\n}".into(),
            tail: String::new(),
            completeness: judged.then(crate::completeness::Completeness::default),
            used: Vec::new(),
        };
        let states = vec![LayerState { layer: LayerId::new("db"), recorded_revision: None, writes: 1, completion }];
        let result = one_state_json_with_folder(StateRead::Read { value, states }, &[], None, pending);
        let json: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
        assert_eq!(json.get("completeness").cloned(), expected.map(|detail| serde_json::json!({
            "complete": false, "reasons": [{"kind": "incomplete-index", "detail": detail}]
        })), "{pending:?}");
    }
}
