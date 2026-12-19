use super::QueuedPlace;
use serde_json::{Map, Value};

impl QueuedPlace {
    pub fn write_json(&self, object: &mut Map<String, Value>) {
        object.insert("queuePlace".into(), self.jobs_ahead.into());
        if self.cold_builds_ahead != 0 {
            object.insert("coldBuildsAhead".into(), self.cold_builds_ahead.into());
        }
    }
}
