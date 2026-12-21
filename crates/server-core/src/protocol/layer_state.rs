#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerState {
    Queued,
    Waiting { message: String },
    Running,
    Failed { message: String },
    Built,
    OlderFormat,
}
