//! One raw answer the Done 13 check judges, with what forms.tsv says about how it was asked. A type with no behaviour
//! has no sibling test; read_done_answer's tests prove how it is filled.

/// One raw answer: lib.sh's capture split into its stdout and stderr lines, never normalised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoneAnswer {
    /// `<tool>/<id>`, the forms.tsv answer id.
    pub id: String,
    /// The tool: the id before its `/` (callers, impact, orphans or affected).
    pub tool: String,
    /// Asked through Tessera's CLI; false for the MCP tool.
    pub cli: bool,
    /// Asked in the CLI's `--quiet` (`-q`) form, which writes only its entries on stdout.
    pub quiet: bool,
    /// The stdout lines, without their newlines.
    pub stdout: Vec<String>,
    /// The stderr lines, without their newlines; empty when the answer wrote none.
    pub stderr: Vec<String>,
}
