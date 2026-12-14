//! `OrphansAnswer`: what one orphans call found, before it is rendered.
//! No sibling test: a plain type. `run_orphans_tests.rs` and `render_orphans_answer_tests.rs` prove the values it
//! carries and how each is rendered.

use tool_orphans_report::OrphansOutput;

/// The outcome of `run_orphans`: a refusal given before the index was read, answered as it is (it carries no `Index:`
/// lines); guidance given after the index was read, with why its query did not run and the project-relative paths it
/// used (rendered as complete false with a `not-run` reason giving that why, then, as text, the `Stale:` lines of the
/// used paths that differ on disk and the `Index:` lines or, for JSON, as an object of the same); or the report with
/// the format it is to be rendered in (`json` true for JSON, false for text).
#[derive(Debug, Clone, PartialEq)]
pub enum OrphansAnswer {
    Guidance(String),
    ReadGuidance { text: String, why: String, used: Vec<String> },
    Report { output: OrphansOutput<tool_support_completeness::Completeness>, json: bool },
}
