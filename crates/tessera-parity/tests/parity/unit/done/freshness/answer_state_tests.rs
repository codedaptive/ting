use crate::done::freshness::answer_state;

fn zut_answer_state() {
    for (case, raw, json, top_writes) in [
        ("a text answer", "entry\n\nIndex: 1111111 write 4\n--- exit 0 ---\n", false, Some(4)),
        (
            "a JSON object, with stderr after it",
            "{\n  \"indexState\": [{\"folder\": \"/r\", \"revision\": null, \"writes\": 6}]\n}\n--- stderr ---\nnote\n--- exit 0 ---\n",
            true,
            Some(6),
        ),
        ("a JSON array names no state", "[\n  1\n]\n--- exit 0 ---\n", true, None),
    ] {
        let (state, got_json) = answer_state(raw);
        assert_eq!(got_json, json, "{case}: form");
        assert_eq!(state.ok().map(|state| state.layers[0].writes), top_writes, "{case}: state");
    }
}

case_table! {
    zut_answer_state,
}
