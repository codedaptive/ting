//! Read only the prior state for this project; untracked calls have no session block.
use crate::ExploreDiagnostics;
use serde_json::json;
use tool_explore_session::ExploreProjectState;
impl ExploreDiagnostics {
    pub fn note_session(&mut self, prior: Option<&ExploreProjectState>) {
        let Some(prior) = prior else {
            return;
        };
        let mut files: Vec<(String, Vec<[u32; 2]>, u64)> = Vec::new();
        for call in prior.calls.iter().rev() {
            for f in &call.emission.files {
                let spans = f.ranges.iter().map(|r| [r.start, r.end]);
                if let Some((_, ranges, bytes)) = files.iter_mut().find(|(p, _, _)| p == &f.path) {
                    ranges.extend(spans);
                    *bytes = bytes.saturating_add(f.bytes);
                } else {
                    files.push((f.path.clone(), spans.collect(), f.bytes));
                }
            }
        }
        self.session = Some(json!({"callIndex":prior.call_count.saturating_add(1),"priorCalls":prior.call_count,
   "priorResponseChars":prior.response_bytes,"priorFiles":files.into_iter().map(|(path,ranges,bytes)|json!({"path":path,"ranges":ranges,"bytes":bytes})).collect::<Vec<_>>() }));
    }
}
