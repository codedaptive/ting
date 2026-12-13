//! Normalize and file an emission, evicting detail in the safe direction.
use crate::{
    coalesce_ranges, explore_project_key, ExploreCallRecord, ExploreEmission, ExploreProjectState,
    ExploreSessionState, EXPLORE_SESSION_LIMITS,
};
impl ExploreSessionState {
    pub fn record(&mut self, mut emission: ExploreEmission) -> Option<ExploreCallRecord> {
        let key = explore_project_key(&emission.project_root)?;
        let index = self.projects.iter().position(|(k, _)| k == &key);
        let mut state = index.map(|i| self.projects.remove(i).1).unwrap_or_else(|| ExploreProjectState {
            project_root: emission.project_root.clone(),
            call_count: 0,
            response_bytes: 0,
            calls: Vec::new(),
        });
        state.call_count = state.call_count.saturating_add(1);
        state.response_bytes = state.response_bytes.saturating_add(emission.response_bytes);
        emission.files.retain(|f| !f.path.is_empty());
        for file in &mut emission.files {
            let (ranges, truncated) = coalesce_ranges(&file.ranges, EXPLORE_SESSION_LIMITS[3]);
            file.ranges = ranges;
            file.ranges_truncated |= truncated;
            if file.fingerprint.as_ref().is_some_and(String::is_empty) {
                file.fingerprint = None;
            }
        }
        if emission.files.len() > EXPLORE_SESSION_LIMITS[2] {
            emission.files.sort_by(|a, b| b.bytes.cmp(&a.bytes));
            emission.files.truncate(EXPLORE_SESSION_LIMITS[2]);
        }
        let record = ExploreCallRecord { index: state.call_count, emission };
        state.calls.push(record.clone());
        if state.calls.len() > EXPLORE_SESSION_LIMITS[1] {
            state.calls.remove(0);
        }
        self.projects.push((key, state));
        if self.projects.len() > EXPLORE_SESSION_LIMITS[0] {
            self.projects.remove(0);
        }
        Some(record)
    }
}
