use std::borrow::Cow;
use std::path::Path;

use super::ask_first::ask_first;
use super::{classify_jobs, QueueStatus};

impl QueueStatus {
    pub(crate) fn classified(&self, dir: &Path) -> Cow<'_, Self> {
        if self.pending.is_empty() {
            return Cow::Borrowed(self);
        }
        let mut queue = self.clone();
        for (id, _, runner, base) in classify_jobs(dir, std::mem::take(&mut queue.pending)) {
            if let Some(base) = base {
                queue.bases.insert(id.clone(), base);
            }
            queue.runners.insert(id, runner);
        }
        if !queue.asked.is_empty() {
            ask_first(&mut queue.waiting, &mut queue.asked, &queue.queued_at, &queue.bases, &queue.graph_needs, |_| false);
        }
        Cow::Owned(queue)
    }
}
