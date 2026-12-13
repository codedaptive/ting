//! A diagnostic destination, never an agent-facing response field.
pub(super) enum DiagnosticSink {
    Table,
    Json,
    File(String),
}
