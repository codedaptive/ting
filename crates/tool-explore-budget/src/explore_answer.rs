//! The rendered answer and only source the caller can prove was delivered or already held.
use serde_json::Value;
use tool_explore_diagnostics::ExploreDiagnostics;
use tool_explore_session::ExploreEmission;
pub struct ExploreAnswer {
    pub text: String,
    pub emission: ExploreEmission,
    /// The paths of the file sections `text` holds, in order; a stale file's header-only section counts.
    pub section_paths: Vec<String>,
    /// The call's diagnostics and their final report, not yet written: the caller writes the report (`emit`) once,
    /// for the read it answers from.
    pub diagnostics: Option<(ExploreDiagnostics, Value)>,
}
