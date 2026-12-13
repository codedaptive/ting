//! The Svelte extractor: the fork's `SvelteExtractor` (`src/extraction/svelte-extractor.ts`).

mod extract_svelte;
mod is_module_script;
mod svelte_runes;
mod svelte_template_calls;
pub use extract_svelte::extract_svelte;
pub(crate) use is_module_script::is_module_script;
pub(crate) use svelte_runes::SVELTE_RUNES;
pub(crate) use svelte_template_calls::svelte_template_calls;
