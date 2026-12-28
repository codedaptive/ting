use super::lineage_json::lineage_json;
use super::status_facts::StatusFacts;
use super::status_lineage_of;
use ::serde_json::{json, Value};

impl StatusFacts {
    pub(super) fn add_read_parts(&self, report: &mut Value) {
        if let Some(read) = &self.lineage {
            report["lineage"] = lineage_json(&status_lineage_of(read));
        }
        if !self.not_read_in_time.is_empty() {
            let keys: Vec<_> = self.not_read_in_time.iter().flat_map(|part| part.json_keys()).copied().collect();
            for object in [None, Some("index")] {
                let target = match object {
                    None => &mut *report,
                    Some(key) => &mut report[key],
                };
                if let Some(fields) = target.as_object_mut() {
                    fields.retain(|key, _| !keys.contains(&key.as_str()));
                }
            }
            report["notReadInTime"] = json!(keys);
        }
    }
}
