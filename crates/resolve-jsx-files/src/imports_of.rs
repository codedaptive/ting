//! `ImportsOf`: one `importsOf` of the fork (4fdda779 callback-synthesizer.ts:2630-2635, 2698-2701).

use std::cell::OnceCell;
use std::collections::HashMap;

use ::shared_model::Language;

/// The local name → imported file map one `importsOf` fills on first use, read as `language`.
#[derive(Clone, Copy)]
pub struct ImportsOf<'c> {
    pub cell: &'c OnceCell<HashMap<String, String>>,
    pub language: Language,
}
