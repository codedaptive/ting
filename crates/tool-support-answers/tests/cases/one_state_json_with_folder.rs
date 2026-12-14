use graph_data::{IndexCompletion, LayerId, LayerState};
use store_types::StateRead;

use tool_support_answers::one_state_json_with_folder::one_state_json_with_folder;
use tool_support_answers::OneStateAnswer;
use tool_support_revision::RevisionMove;
use tool_support_state::unsettled_json;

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
        assert_eq!(one_state_json_with_folder(read(), &stale, moved.as_ref()).content[0].text, expected, "{name}");
    }
}

/// An unsettled read has no answer object of its own, so it is its own setup: `unsettled_json`'s object, with
/// `folderRevision` right after `indexState` when the folder moved, and unchanged when it did not.
#[test]
fn one_state_json_with_folder_names_the_folder_on_an_unsettled_read() {
    let moved =
        |head: Option<&str>| Some(RevisionMove { recorded: "pin".to_string(), head: head.map(str::to_string) });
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
        let text = one_state_json_with_folder(StateRead::Unsettled { states }, &[], moved.as_ref()).content[0]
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
        // A top-level key opens a line at two spaces; none between the two keys puts `folderRevision` right after
        // `indexState`, and it is the last key.
        assert!(index_pos < folder_pos && !text[index_pos..folder_pos].contains("\n  \""), "{name}: {text}");
        assert!(text.ends_with(&format!("\"folderRevision\": {folder}\n}}")), "{name}: {text}");
    }
}
