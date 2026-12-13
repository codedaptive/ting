use serde_json::{json, Value};

use super::done_xiu_support::{answers, outcomes, SHAPES};
use crate::done::xiu::judge_symbol;
use crate::done::xiu::XiuOutcome::{self, Fail, Pass};

fn circle() -> Value {
    json!({"id": "src/shapes.rs::Circle", "name": "Circle", "kind": "struct", "file": "src/shapes.rs",
        "start_line": 2, "end_line": 4, "start_byte": 90, "end_byte": 132, "hash": "H",
        "source": "pub struct Circle {\n    pub radius: f64,\n}"})
}

fn make_circle() -> Value {
    json!({"id": "src/shapes.rs::make_circle", "name": "make_circle", "kind": "function", "file": "src/shapes.rs",
        "start_line": 12, "end_line": 14, "start_byte": 229, "end_byte": 290, "hash": "H",
        "source": "pub fn make_circle() -> Circle {\n    Circle { radius: 1.0 }\n}"})
}

fn zut_judge_symbol() {
    type Edit = fn(&mut Value, &mut Value);
    let rows: [(&str, Edit, [XiuOutcome; 5]); 8] = [
        ("all as the spec says", |_, _| {}, [Pass, Pass, Pass, Pass, Pass]),
        ("char offsets", |id, _| { id["start_byte"] = json!(87); id["end_byte"] = json!(129); }, [Pass, Pass, Pass, Fail, Pass]),
        ("wrong kind and old hash", |id, _| { id["kind"] = json!("class"); id["hash"] = json!("OLD"); }, [Fail, Pass, Fail, Pass, Pass]),
        ("no source", |id, _| { id.as_object_mut().map(|o| o.remove("source")); }, [Fail, Pass, Pass, Fail, Pass]),
        ("bare name for id", |id, _| id["id"] = json!("Circle"), [Pass, Fail, Pass, Pass, Pass]),
        ("not an object", |id, _| *id = json!("not indexed"), [Fail, Fail, Fail, Fail, Pass]),
        ("name answers candidates", |_, name| name["candidates"] = json!([]), [Pass, Pass, Pass, Pass, Fail]),
        ("name one line early", |_, name| { name["start_line"] = json!(11); name["end_line"] = json!(13); }, [Pass, Pass, Pass, Pass, Fail]),
    ];
    for (case, edit, want) in rows {
        let (mut id, mut name) = (circle(), make_circle());
        edit(&mut id, &mut name);
        let text = |value: &Value| value.as_str().map(String::from).unwrap_or_else(|| value.to_string());
        let set = answers(
            &[("hash.a1_id.src/shapes.rs", "H"), ("hash.a1_name.src/shapes.rs", "H")],
            &[("a1_id", &text(&id)), ("a1_name", &text(&name))],
            &[("a1_id", "src/shapes.rs", SHAPES), ("a1_name", "src/shapes.rs", SHAPES)],
        );
        let verdicts = judge_symbol(&set);
        let ids = ["A1-fields", "A1-id", "A1-hash", "A1-span", "A1-name"];
        assert_eq!(outcomes(&verdicts), ids.into_iter().zip(want).collect::<Vec<_>>(), "{case}");
    }
}

case_table! {
    zut_judge_symbol,
}
