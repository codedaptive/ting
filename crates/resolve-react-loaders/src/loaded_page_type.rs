//! `LoadedPage`: what `loaded_page` and `value_loader` answer, the fork's `{ spec, member }` (4fdda779
//! frameworks/react.ts:824). Named `loaded_page_type.rs` because `loaded_page.rs` holds the function of the same name.

/// A page as the module that holds it and the export that is it.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedPage {
    pub spec: String,
    pub member: String,
}
