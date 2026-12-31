//! `OVERLAY_BUILD_KEY`: the overlay's metadata key of a build under way.
//!
//! Proven by the tests `zit_overlay_build_writes_only_the_changed_files` and
//! `zit_overlay_build_stopped_partway_is_finished_by_finish_overlay` (crates/ccting/tests/sync/overlay_engine.rs).

/// The overlay store's metadata key that reads "1" while a build is under way and empty otherwise. `build_overlay`
/// sets it in the same write as the pin, before any row, and the build's sync clears it as its last write, so an
/// overlay holding it may hold partial rows and `finish_overlay` is meant to finish the build before the stack answers.
pub const OVERLAY_BUILD_KEY: &str = "overlay_build_under_way";
