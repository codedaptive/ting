use super::Lane;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Runner {
    pub repo: String,
    pub lane: Lane,
}
