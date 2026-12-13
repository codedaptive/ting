//! Fork constants kept together because allocation and rendering spend the same promises.
pub struct ExploreAllocationPolicy {
    pub cliff_fraction: f64,
    pub cliff_max: f64,
    pub min_chars: usize,
    pub max_share: f64,
    pub file_overhead: usize,
    pub spine_weight_boost: f64,
    pub whole_file_grace_fraction: f64,
    pub whole_file_grace_max: usize,
    pub whole_file_buy_fraction: f64,
    pub whole_file_buy_overshoot_fraction: f64,
}
