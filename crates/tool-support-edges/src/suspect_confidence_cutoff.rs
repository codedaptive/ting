/// The fork's suspects `LOW_CONFIDENCE`: an edge whose confidence is strictly below it is low-confidence (SPEC rule
/// 50). Named apart from orphans' `LOW_CONFIDENCE` of 0.7, which belongs to a different rule.
pub const SUSPECT_CONFIDENCE_CUTOFF: f64 = 0.8;
