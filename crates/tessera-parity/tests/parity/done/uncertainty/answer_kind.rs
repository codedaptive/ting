//! The shapes of answer the Done 14 judges read. A type with no behaviour has no sibling test; kind_of_answer's tests
//! prove how an answer gets one.

/// One answer's shape: which tool printed it, and in which form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerKind {
    /// The MCP tool `explore` or the CLI's `explore`: Relationships lines and Flow steps.
    ExploreText,
    /// The MCP tool `impact`'s text: entries `name:line`, comma-separated under each file.
    ImpactMcpText,
    /// The CLI's `impact` text: one `kind name:line` entry per line under each file.
    ImpactCliText,
    /// The CLI's `impact -j`: definitions with their edges and entries.
    ImpactJson,
    /// The CLI's `affected` text: one test path per line.
    AffectedText,
    /// The CLI's `affected -j`: `affectedTests` and `uncertainTests`.
    AffectedJson,
    /// The MCP tool `suspects` in JSON: rule 50's reference list.
    Suspects,
    /// A CLI command's `--help`.
    Help,
}
