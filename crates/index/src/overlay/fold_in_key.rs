//! `FOLD_IN_KEY`: the base's metadata key of a fold under way.
//!
//! Proven by the tests `zit_fold_in_updates_only_the_landed_files` and
//! `zit_fold_interrupted_after_its_first_row_keeps_its_last_revision_under_its_marks_and_folds_again`

/// The base store's metadata key holding the fold under way, `{"from": "<old commit>", "paths": [..]}`: the commit
/// the base claimed before the fold and every path the fold syncs. Written before the fold's first row (by no fold that writes none) and cleared
/// with the landed revision's stamp, so a fold that stops between the two is folded again over the same paths. Empty
/// or absent when no fold is under way.
pub const FOLD_IN_KEY: &str = "fold_in_under_way";
