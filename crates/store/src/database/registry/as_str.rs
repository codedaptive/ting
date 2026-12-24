use super::StoreState;

impl StoreState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Preparing => "preparing",
            Self::Publishing => "publishing",
            Self::Published => "published",
            Self::Retiring => "retiring",
        }
    }
}
