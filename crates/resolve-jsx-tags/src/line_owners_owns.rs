//! `LineOwners::owns` (4fdda779 callback-synthesizer.ts:2692-2693).

use crate::line_owners::LineOwners;

impl LineOwners {
    /// `None` when the node `id` owns no lines by this rule (a function, which reads its whole span); else whether
    /// it owns `line`. A value owns a line no function or class holds and only it is on; the file, a line no node
    /// holds (and any line past its last).
    pub(crate) fn owns(&self, id: &str, line: u32) -> Option<bool> {
        let at = usize::try_from(line).unwrap_or(usize::MAX);
        if self.file.as_ref().is_some_and(|file| file.id == id) {
            return Some(self.held.get(at).is_none_or(|&h| h == 0));
        }
        self.values
            .iter()
            .any(|v| v.id == id)
            .then(|| self.held.get(at) != Some(&1) && self.values_on.get(at) == Some(&1))
    }
}
