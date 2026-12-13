use serde_json::{json, Value};

use super::done_xiu_support::{answers, outcomes, SHAPES};
use crate::done::xiu::judge_changed;
use crate::done::xiu::XiuOutcome::{self, Fail, Pass};

/// added_later after both edits: bytes 331..367, lines 19-21.
fn added_later() -> Value {
    json!({"id": "src/shapes.rs::added_later", "file": "src/shapes.rs", "start_byte": 331, "end_byte": 367,
        "start_line": 19, "end_line": 21, "hash": "HA", "source": "pub fn added_later() -> u8 {\n    7\n}"})
}

fn zut_judge_changed() {
    let refused = r#"[{"path":"notes.txt","reason":"Tessera does not index this file."},{"path":"../outside.rs","reason":"outside the project"}]"#;
    let shapes_only = format!(r#"{{"accepted":["src/shapes.rs"],"refused":{refused}}}"#);
    let shapes_only = shapes_only.as_str();
    let no_reason = r#"{"accepted":["src/shapes.rs"],"refused":[{"path":"notes.txt","reason":""},{"path":"../outside.rs","reason":"outside"}]}"#;
    let one_refused = r#"{"accepted":["src/shapes.rs"],"refused":[{"path":"notes.txt","reason":"not indexed"}]}"#;
    let notes_too = format!(r#"{{"accepted":["src/shapes.rs","notes.txt"],"refused":{refused}}}"#);
    let none_accepted = format!(r#"{{"accepted":[],"refused":{refused}}}"#);
    let mut stale = added_later();
    stale["stale"] = json!(true);
    let mut old_hash = added_later();
    old_hash["hash"] = json!("HE");
    let mut char_span = added_later();
    char_span["start_byte"] = json!(328);
    char_span["end_byte"] = json!(364);
    let rows: [(&str, &str, Value, [XiuOutcome; 2]); 10] = [
        ("accepted and re-read", shapes_only, added_later(), [Pass, Pass]),
        ("accepts notes.txt as well as refusing it", &notes_too, added_later(), [Fail, Pass]),
        ("no refused list", r#"{"accepted":["src/shapes.rs"]}"#, added_later(), [Fail, Pass]),
        ("a refusal with an empty reason", no_reason, added_later(), [Fail, Pass]),
        ("../outside.rs not refused", one_refused, added_later(), [Fail, Pass]),
        ("src/shapes.rs not accepted", &none_accepted, added_later(), [Fail, Pass]),
        ("no builder sentence", "No builder is running for this repository.", added_later(), [Fail, Pass]),
        ("still stale", shapes_only, stale, [Pass, Fail]),
        ("hash before the edit", shapes_only, old_hash, [Pass, Fail]),
        ("char offsets", shapes_only, char_span, [Pass, Fail]),
    ];
    let edited = format!("// edited by done-11\n{SHAPES}\npub fn added_later() -> u8 {{\n    7\n}}\n");
    for (case, changed, reread, want) in rows {
        let set = answers(
            &[("hash.a1_after_changed.src/shapes.rs", "HA")],
            &[("a4_changed", changed), ("a1_after_changed", &reread.to_string())],
            &[("a1_after_changed", "src/shapes.rs", &edited)],
        );
        let verdicts = judge_changed(&set);
        assert_eq!(outcomes(&verdicts), [("A4-accepted", want[0]), ("A4-reread", want[1])], "{case}");
        if case == "no builder sentence" {
            assert_eq!(verdicts[0].answer, changed, "the text is the answer");
        }
    }
}

case_table! {
    zut_judge_changed,
}
