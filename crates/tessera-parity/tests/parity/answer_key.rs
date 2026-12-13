//! The name of one answer in an answer set: which tool, which query.

/// One answer's name. On disk it is the file `<tool>/<query>.txt` under an answer-set folder; `query` may hold
/// `/` (a scenario's steps live under `scenarios/<scenario>/`). Ordered by tool, then query, so every report and
/// every walk over a set comes out in the same order. `new` is in answer_key_new.rs, `Display` ("tool/query") in
/// answer_key_display.rs.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnswerKey {
    pub tool: String,
    pub query: String,
}
