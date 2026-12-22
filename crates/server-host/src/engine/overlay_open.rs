#[derive(Debug, PartialEq, Eq)]
pub(crate) enum OverlayOpen {
    Finished,
    Building(String),
    Failed(String),
}
