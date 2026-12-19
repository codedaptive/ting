use crate::JobKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobEvent {
    Fault { kind: JobKind, root: String, message: String },
    Start { kind: JobKind, root: String },
    End { kind: JobKind, root: String, error: Option<String> },
}
