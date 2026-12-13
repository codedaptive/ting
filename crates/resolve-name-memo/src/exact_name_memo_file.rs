//! `ExactNameMemo::file`.

use std::sync::{Arc, PoisonError};

use crate::exact_name_memo::ExactNameMemo;
use crate::file_text::FileText;
use resolve_base_model::context::ResolutionContext;

impl ExactNameMemo {
    /// The text and lines of the file at `path`, read with one `ctx.read_file` for the memo's life; `None` when it
    /// cannot be read, an answer kept like any other.
    pub fn file(&self, ctx: &dyn ResolutionContext, path: &str) -> Option<Arc<FileText>> {
        if let Some(known) = self.files.lock().unwrap_or_else(PoisonError::into_inner).get(path) {
            return known.clone();
        }
        let read = ctx.read_file(path).map(|text| {
            let lines = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_owned()).collect();
            Arc::new(FileText { text, lines })
        });
        self.files.lock().unwrap_or_else(PoisonError::into_inner).insert(path.to_owned(), read.clone());
        read
    }
}
