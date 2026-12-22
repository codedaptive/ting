mod builder_guidance;
mod engine;
mod engine_ensure_start;
mod engine_gone_layer_base;
mod engine_registered_overlay_open;
mod engine_is_pinned_open;
mod engine_new;
mod engine_open_pinned;
mod engine_stop;
mod engine_with_builder;
mod engine_overlay_built_on_disk;
mod overlay_open;
mod engine_overlay_updating;
#[cfg(test)]
mod engine_overlay_updating_tests;
pub(crate) use builder_guidance::BuilderGuidance;
pub use engine::Engine;
pub(crate) use overlay_open::OverlayOpen;
#[cfg(all(unix, any(test, feature = "test-support")))]
pub mod shutdown_settles_measurement;
#[cfg(test)]
mod engine_gone_layer_base_tests;
#[cfg(test)]
mod engine_is_pinned_open_tests;
#[cfg(test)]
mod engine_new_tests;
#[cfg(test)]
pub(crate) mod engine_ensure_start_tests;
#[cfg(test)]
pub(crate) mod engine_registered_overlay_open_tests;
#[cfg(test)]
mod engine_open_pinned_tests;
#[cfg(test)]
mod engine_overlay_built_on_disk_tests;
#[cfg(test)]
mod engine_tests;
#[cfg(test)]
mod engine_stop_tests;
#[cfg(test)]
mod engine_with_builder_tests;
mod engine_with_savings_dir;
#[cfg(test)]
mod engine_with_savings_dir_tests;
