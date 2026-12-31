#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutingEvidence {
    pub before: String,
    pub after: String,
    pub lock: Option<String>,
}
