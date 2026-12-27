use super::View;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewOutcome {
    Taken(View),
    NoCurrentGeneration,
    PinUnavailable { identity: String },
}
