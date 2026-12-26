mod builder_guidance;
mod engine;
mod engine_is_pinned_open;
mod engine_lineage_over;
#[cfg(test)]
mod engine_lineage_over_tests;
mod engine_new;
mod engine_open_pinned;
mod engine_stop;
mod engine_with_builder;
mod engine_with_lineage_check;
mod engine_with_vcs_root;
mod engine_vcs_root;
#[cfg(test)]
mod engine_vcs_root_tests;
mod engine_own_layer_built;
#[cfg(test)]
mod engine_own_layer_built_tests;
mod engine_own_layer_built_for_status;
#[cfg(test)]
mod engine_own_layer_built_for_status_tests;
mod engine_own_layer_open;
#[cfg(test)]
mod engine_own_layer_open_tests;
mod engine_overlay_updating;
pub(crate) use builder_guidance::BuilderGuidance;
pub use engine::Engine;
#[cfg(all(unix, any(test, feature = "test-support")))]
pub mod shutdown_settles_measurement;
#[cfg(test)]
mod engine_is_pinned_open_tests;
#[cfg(test)]
mod engine_new_tests;
#[cfg(test)]
mod engine_open_pinned_tests;
#[cfg(test)]
mod engine_tests;
#[cfg(test)]
mod engine_stop_tests;
#[cfg(test)]
mod engine_with_builder_tests;
mod engine_with_savings_dir;
#[cfg(test)]
mod engine_with_savings_dir_tests;
