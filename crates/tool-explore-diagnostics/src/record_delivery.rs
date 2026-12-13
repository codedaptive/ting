//! Record the budget spent and the source delivered for each file.
use crate::ExploreDiagnostics;
use tool_explore_session::ExploreLineRange;

impl ExploreDiagnostics {
    pub fn record_skip(&mut self, path: &str, reason: &str) {
        if let Some(f) =
            self.files.iter_mut().find(|f| f.path == path && f.render.is_none() && f.skipped.is_none())
        {
            f.skipped = Some(reason.into());
        }
    }

    pub fn record_spendable(&mut self, path: &str, chars: usize) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.spendable = Some(chars);
        }
    }

    pub fn record_render(&mut self, path: &str, render: &str, source_chars: usize, clipped: bool) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.render = Some(render.into());
            f.emitted_chars = source_chars;
            f.clipped = clipped;
            f.skipped = None;
        }
    }

    pub fn record_funded(&mut self, path: &str, chars: usize) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.funded = Some(chars);
        }
    }

    pub fn record_dedup(&mut self, path: &str, saved_chars: usize, covered: &[ExploreLineRange]) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.dedup_saved_chars = saved_chars;
            f.dedup_covered = covered.iter().map(|r| [r.start, r.end]).collect();
        }
    }
}
