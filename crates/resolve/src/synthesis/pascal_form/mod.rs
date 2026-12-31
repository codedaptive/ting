//! Delphi form code-behind: the unit-to-form link (4fdda779, callback-synthesizer.ts:3659-3688).

mod pascal_form_edges;
#[cfg(test)]
mod pascal_form_edges_tests;

pub use pascal_form_edges::pascal_form_edges;

mod pascal_form_reach;
pub(crate) use pascal_form_reach::pascal_form_reach;
#[cfg(test)]
mod pascal_form_reach_tests;
