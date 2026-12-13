//! The word a run-records file and the verdict use for a side.
use super::Side;

/// `fork` or `tessera`.
pub fn side_name(side: Side) -> &'static str {
    match side {
        Side::Fork => "fork",
        Side::Tessera => "tessera",
    }
}
