//! `SynthesizedHop`: how a synthesized (dynamic-dispatch) hop reads.

/// What bridged a synthesized call edge and where it was wired. Static parsing cannot see a handler registered in
/// one place and run in another, so the resolver synthesizes the `calls` edge across it; whatever prints that hop
/// says what bridged it, from this one wording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SynthesizedHop {
    /// What bridged the hop: "callback via `subscribe`", "interface → impl", "redux thunk".
    pub summary: String,
    /// What the call-paths rendering adds after the summary (the queue a job runs on, a socket message's
    /// direction, what an HTTP hop is); empty when nothing.
    pub detail: String,
    /// Where the hop was wired up (`file:line`), when the synthesizer recorded it as a string.
    pub registered_at: Option<String>,
}
