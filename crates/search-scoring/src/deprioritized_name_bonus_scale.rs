//! `DEPRIORITIZED_NAME_BONUS_SCALE`: the fork's constant of the same name (queries.ts, #982).

/// How much of the name-match bonus a deprioritized path keeps: damped, not zeroed, so a query that targets that
/// tree still ranks it. Derived: the prefix arm of `name_match_bonus` stays below 40 and a deprioritized node also
/// takes the −15 path penalty, so `80 × scale − 15 > 40` keeps a damped whole-query exact match above any prefix
/// match; 0.75 gives 45. The fork measured 0.25 breaking that on django and 0.5 clearing barely more crowd-out.
pub const DEPRIORITIZED_NAME_BONUS_SCALE: f64 = 0.75;
