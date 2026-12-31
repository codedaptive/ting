use super::LINEAGE_LEVEL_CEILING;

pub fn lineage_within_ceiling(levels: usize) -> bool {
    levels <= LINEAGE_LEVEL_CEILING
}
