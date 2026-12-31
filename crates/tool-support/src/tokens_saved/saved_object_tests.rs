// codechi:test zut
use serde_json::{json, Value};

use super::saved_object::saved_object;

#[test]
fn saved_object_counts_tokens_half_up_and_floors_saved_and_percent() {
    let rows: [(&str, (usize, usize, usize), Value); 6] = [
        (
            "large baseline",
            (3, 2_161_007, 6),
            json!({"files": 3, "baseline_chars": 2_161_007, "output_chars": 6, "baseline_tokens": 540_252,
                   "output_tokens": 2, "tokens_saved": 540_250, "percent": 99}),
        ),
        (
            "answer larger than baseline",
            (1, 5, 6),
            json!({"files": 1, "baseline_chars": 5, "output_chars": 6, "baseline_tokens": 1,
                   "output_tokens": 2, "tokens_saved": 0, "percent": 0}),
        ),
        (
            "nothing",
            (0, 0, 0),
            json!({"files": 0, "baseline_chars": 0, "output_chars": 0, "baseline_tokens": 0,
                   "output_tokens": 0, "tokens_saved": 0, "percent": 0}),
        ),
        (
            "no baseline",
            (0, 0, 9),
            json!({"files": 0, "baseline_chars": 0, "output_chars": 9, "baseline_tokens": 0,
                   "output_tokens": 2, "tokens_saved": 0, "percent": 0}),
        ),
        (
            "even percent",
            (2, 400, 100),
            json!({"files": 2, "baseline_chars": 400, "output_chars": 100, "baseline_tokens": 100,
                   "output_tokens": 25, "tokens_saved": 75, "percent": 75}),
        ),
        (
            "percent rounded down",
            (1, 30, 10),
            json!({"files": 1, "baseline_chars": 30, "output_chars": 10, "baseline_tokens": 8,
                   "output_tokens": 3, "tokens_saved": 5, "percent": 62}),
        ),
    ];
    for (name, (files, baseline_chars, output_chars), expected) in rows {
        let saved = saved_object(files, baseline_chars, output_chars);
        assert_eq!(saved, expected, "{name}");
        let keys: Vec<&str> = saved.as_object().into_iter().flat_map(|object| object.keys()).map(String::as_str).collect();
        assert_eq!(
            keys,
            ["files", "baseline_chars", "output_chars", "baseline_tokens", "output_tokens", "tokens_saved", "percent"],
            "{name}"
        );
    }
}
