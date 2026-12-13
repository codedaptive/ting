//! A 700-character floor protects readable slices; a 15% cliff makes low-evidence files pointers.
use crate::ExploreAllocationPolicy;
pub const ALLOCATION_POLICY: ExploreAllocationPolicy = ExploreAllocationPolicy {
    cliff_fraction: 0.15,
    cliff_max: 10.0,
    min_chars: 700,
    max_share: 0.7,
    file_overhead: 200,
    spine_weight_boost: 2.0,
    whole_file_grace_fraction: 0.15,
    whole_file_grace_max: 800,
    whole_file_buy_fraction: 0.6,
    whole_file_buy_overshoot_fraction: 0.15,
};
