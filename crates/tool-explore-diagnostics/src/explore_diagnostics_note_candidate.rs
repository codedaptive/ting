//! Register a ranked candidate; a repeated path replaces its measurements in place.
use crate::{ExploreCandidateMeta, ExploreDiagnosticFile, ExploreDiagnostics};
impl ExploreDiagnostics {
    pub fn note_candidate(&mut self, path: &str, meta: ExploreCandidateMeta) {
        let file = ExploreDiagnosticFile { path: path.into(), meta, ..Default::default() };
        if let Some(slot) = self.files.iter_mut().find(|f| f.path == path) {
            *slot = file;
        } else {
            self.files.push(file);
        }
    }
}
