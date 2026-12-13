//! `silent_region_at`: the fork's `LiquidExtractor.silentRegionAt`.

/// The first of `regions` (`silent_regions`) that holds `index`, if any.
pub(crate) fn silent_region_at(regions: &[(usize, usize)], index: usize) -> Option<(usize, usize)> {
    regions.iter().copied().find(|&(start, end)| index >= start && index < end)
}
