//! SvelteKit synthesis: page and layout to loader hooks (4fdda779 callback-synthesizer.ts:3705-3745), page route to its
//! component and `<a href>` links to pages (sveltekit-synthesizer.ts:47-163).

mod sveltekit_link_edges;
mod sveltekit_load_edges;
mod sveltekit_page_component_edges;
#[cfg(test)]
mod sveltekit_load_edges_tests;
#[cfg(test)]
mod sveltekit_page_component_edges_tests;
#[cfg(test)]
mod sveltekit_link_edges_tests;

pub use sveltekit_link_edges::sveltekit_link_edges;
pub use sveltekit_load_edges::sveltekit_load_edges;
pub use sveltekit_page_component_edges::sveltekit_page_component_edges;

mod sveltekit_load_reach;
pub(crate) use sveltekit_load_reach::sveltekit_load_reach;

mod sveltekit_link_reach;
pub(crate) use sveltekit_link_reach::sveltekit_link_reach;
#[cfg(test)]
mod sveltekit_link_reach_tests;
#[cfg(test)]
mod sveltekit_load_reach_tests;
