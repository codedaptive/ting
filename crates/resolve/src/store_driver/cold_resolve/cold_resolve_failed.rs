use std::fmt;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColdResolveFailed {
    pub reason: String,
}
impl fmt::Display for ColdResolveFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cold resolve failed: {}", self.reason)
    }
}
impl std::error::Error for ColdResolveFailed {}
