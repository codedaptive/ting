mod lineage_level_ceiling;
mod lineage_within_ceiling;
pub use lineage_level_ceiling::LINEAGE_LEVEL_CEILING;
pub use lineage_within_ceiling::lineage_within_ceiling;
#[cfg(test)]
mod lineage_level_ceiling_tests;
#[cfg(test)]
mod lineage_within_ceiling_tests;
