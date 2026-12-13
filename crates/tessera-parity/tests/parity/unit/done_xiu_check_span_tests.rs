use serde_json::json;

use super::done_xiu_support::SHAPES;
use crate::done::xiu::check_span;

const CIRCLE: &str = "pub struct Circle {\n    pub radius: f64,\n}";

fn zut_check_span() {
    for (case, answer, ok) in [
        ("Circle by bytes", json!({"start_byte": 90, "end_byte": 132, "start_line": 2, "end_line": 4, "source": CIRCLE}), true),
        ("Circle by chars", json!({"start_byte": 87, "end_byte": 129, "start_line": 2, "end_line": 4, "source": CIRCLE}), false),
        (
            "span ending in its newline ends on line 4",
            json!({"start_byte": 90, "end_byte": 133, "start_line": 2, "end_line": 4, "source": format!("{CIRCLE}\n")}),
            true,
        ),
        ("start_line wrong", json!({"start_byte": 90, "end_byte": 132, "start_line": 3, "end_line": 4, "source": CIRCLE}), false),
        ("end_line wrong", json!({"start_byte": 90, "end_byte": 132, "start_line": 2, "end_line": 5, "source": CIRCLE}), false),
        ("source differs", json!({"start_byte": 90, "end_byte": 132, "start_line": 2, "end_line": 4, "source": "pub struct"}), false),
        ("past the end", json!({"start_byte": 90, "end_byte": 400, "start_line": 2, "end_line": 4, "source": CIRCLE}), false),
    ] {
        assert_eq!(check_span(&answer, SHAPES.as_bytes()).is_ok(), ok, "{case}: {:?}", check_span(&answer, SHAPES.as_bytes()));
    }
}

case_table! {
    zut_check_span,
}
