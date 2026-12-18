use super::QueuedPlace;
use serde_json::Value;

impl QueuedPlace {
    pub fn from_json(object: &Value) -> Option<Self> {
        let count = |key: &str| u32::try_from(object.get(key)?.as_u64()?).ok();
        Some(Self {
            jobs_ahead: count("queuePlace")?,
            cold_builds_ahead: count("coldBuildsAhead").unwrap_or_default(),
        })
    }
}
