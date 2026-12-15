//! The Vue extractor: the fork's `VueExtractor` (`src/extraction/vue-extractor.ts`) with its Options API reader
//! (`options`) and its template call scan (`template`).

mod add_options_members;
mod extract_vue;
mod kebab_to_pascal;
mod options;
mod vue_tag_refs;
mod vue_template_call_refs;
pub(crate) use add_options_members::add_options_members;
pub use extract_vue::extract_vue;
pub(crate) use kebab_to_pascal::kebab_to_pascal;
pub(crate) use vue_tag_refs::vue_tag_refs;
pub(crate) use vue_template_call_refs::vue_template_call_refs;

mod template;
