//! The Astro extractor: the fork's `AstroExtractor` (`src/extraction/astro-extractor.ts`).

mod astro_template_calls;
mod extract_astro;
mod find_frontmatter;
mod frontmatter;
pub(crate) use astro_template_calls::astro_template_calls;
pub use extract_astro::extract_astro;
pub(crate) use find_frontmatter::find_frontmatter;
pub(crate) use frontmatter::Frontmatter;
