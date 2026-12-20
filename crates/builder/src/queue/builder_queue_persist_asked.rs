use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::{BuilderQueue, JOB_ASKED};

impl BuilderQueue {
    pub(super) fn persist_asked(&self, id: &str) {
        let value = TypedValue::Text(id.to_owned());
        if self.asked.contains(id) {
            let _ = self.starts.insert(JOB_ASKED, [("id".into(), value)].into());
        } else {
            let _ = self.starts.delete(
                JOB_ASKED,
                &StoragePredicate::Eq(Column::new(JOB_ASKED, "id"), value),
            );
        }
    }
}
