//! Answers with their index state masked, for any comparison whose point is not the index state. Used by
//! `partial_answer_sign`, `routed_tool_commands`, `cli_same_answer`, `server_answered_commands` and `xiu_commands`
//! here, and by `xiu_part_b` and `prompt_hook_first_open` in tests/server (through tests/server/main.rs's `#[path]`).
//!
//! Why the state differs where the answers do not, in `partial_answer_sign` and `routed_tool_commands`: every
//! fixture they compare is settled against disk (`settle_index`) before each server start that answers it, so the
//! catch-up sync the machine server's builder queues when a tool-form call holds
//! the root (`crates/builder/src/builder/open_job.rs`) re-extracts nothing; it still runs a job, and the tests prime
//! each server with `suspects` and wait for the builder's catch-up-end line (`wait_for_catch_up`) before they compare.
//! Settling again after a sparse checkout raises the write count, and so does each server's catch-up
//! (`crates/index/src/engine/job_mark.rs:29`), where server spec rule 52 says a job that writes no row to a complete
//! index should not; a full and a sparse answer read different counts. For text,
//! masking keeps the `Index:` line's presence and everything else exact; for JSON, `masked_json` compares the parsed
//! value with `indexState` replaced, so the order and spacing of keys are not compared.

/// `text` with the rest of every line that starts with `Index: ` replaced by `[state]`; the line itself stays.
pub(crate) fn masked(text: &str) -> String {
    text.split_inclusive('\n')
        .map(|line| match line.strip_prefix("Index: ") {
            Some(rest) if rest.ends_with('\n') => "Index: [state]\n".to_string(),
            Some(_) => "Index: [state]".to_string(),
            None => line.to_string(),
        })
        .collect()
}

/// `text` parsed as JSON, with the top-level `indexState` value, when there is one, replaced by `"[state]"`.
pub(crate) fn masked_json(text: &str) -> serde_json::Value {
    let mut value: serde_json::Value = serde_json::from_str(text).unwrap();
    if let Some(state) = value.get_mut("indexState") {
        *state = "[state]".into();
    }
    value
}
