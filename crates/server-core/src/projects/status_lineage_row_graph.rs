use ::store::registry::StoreState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLineageRowGraph {
    pub identity: Option<String>,
    pub commit: String,
    pub state: StoreState,
}
