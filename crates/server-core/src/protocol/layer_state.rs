#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerState {
    Queued,
    Running,
    Failed { message: String },
    Built,
    OlderFormat,
}
