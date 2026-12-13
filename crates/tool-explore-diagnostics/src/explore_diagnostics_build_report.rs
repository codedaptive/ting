//! Reconcile the final delivered text with the renderer's provisional allocations.
use crate::{attribute_source_bytes, ExploreDiagnostics};
use serde_json::{json, Value};
fn round6(n: f64) -> f64 {
    (n * 1e6).round() / 1e6
}
impl ExploreDiagnostics {
    pub fn build_report(
        &self,
        text: &str,
        allocated_chars: usize,
        hard_ceiling: usize,
        files_included: usize,
    ) -> Value {
        let per_file = attribute_source_bytes(text);
        let envelope = text.encode_utf16().count();
        let mut files = self.files.clone();
        for f in &mut files {
            f.final_chars = per_file.get(&f.path).copied().unwrap_or(0);
            f.share = round6(if envelope > 0 { f.final_chars as f64 / envelope as f64 } else { 0.0 });
            f.allocated_share =
                round6(if allocated_chars > 0 { f.emitted_chars as f64 / allocated_chars as f64 } else { 0.0 });
            f.meta.graph_score = round6(f.meta.graph_score);
            f.meta.penalty = round6(f.meta.penalty);
            if f.render.as_deref().is_some_and(|r| r != "stale-omitted" && r != "backref") && f.final_chars == 0 {
                f.render = Some("dropped".into());
                f.clipped = true;
            }
        }
        let source_chars: usize = files.iter().map(|f| f.final_chars).sum();
        let rendered = files.iter().filter(|f| f.final_chars > 0).count();
        let saved: usize = files.iter().map(|f| f.dedup_saved_chars).sum();
        let backrefs =
            files.iter().filter(|f| f.dedup_saved_chars > 0).map(|f| f.path.clone()).collect::<Vec<_>>();
        let full = files
            .iter()
            .filter(|f| f.render.as_deref() == Some("backref"))
            .map(|f| f.path.clone())
            .collect::<Vec<_>>();
        let reserved: usize = files.iter().map(|f| f.allowance.unwrap_or(0)).sum();
        files.sort_by(|a, b| {
            b.emitted_chars
                .cmp(&a.emitted_chars)
                .then(b.final_chars.cmp(&a.final_chars))
                .then(a.meta.rank.cmp(&b.meta.rank))
        });
        let mut report = json!({"tool":"explore","query":self.query,"projectRoot":self.project_root,
   "indexedFileCount":self.indexed_file_count,"budget":{"maxOutputChars":self.budget.max_output_chars,
   "maxCharsPerFile":self.budget.max_chars_per_file,"maxFiles":self.max_files,"hardCeiling":hard_ceiling},
   "envelope":{"chars":envelope,"allocatedChars":allocated_chars,"overBudget":allocated_chars>self.budget.max_output_chars,
   "truncated":allocated_chars>hard_ceiling,"sourceChars":source_chars,"sourceShare":if envelope>0 {source_chars as f64/envelope as f64} else {0.0},
   "metaChars":envelope.saturating_sub(source_chars),"metaShare":if envelope>0 {envelope.saturating_sub(source_chars) as f64/envelope as f64} else {0.0}},
   "selection":{"scoreFloor":self.score_floor,"maxGraph":self.max_graph,"graphGateThreshold":self.graph_gate_threshold,
   "graphGateApplied":self.graph_gate_applied,"filesGrouped":self.stages[0],"filesPastLowValueFilter":self.stages[1],
   "filesPastScoreFloor":self.stages[2],"filesRanked":self.stages[3],"filesRenderedByLoop":files_included,"filesInFinalOutput":rendered},
   "dedup":{"savedChars":saved,"backReferenced":backrefs,"fullyBackReferenced":full},
   "allocation":{"pool":self.alloc_pool,"cliffAt":round6(self.alloc_cliff_at),"cliffed":self.alloc_cliffed,"reserved":reserved},"files":files});
        if let Some(note) = &self.note {
            report["note"] = json!(note);
        }
        if let Some(session) = &self.session {
            report["session"] = session.clone();
        }
        report
    }
}
