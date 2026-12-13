//! An inclusive 1-based source span.
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExploreLineRange {
    pub start: u32,
    pub end: u32,
}
