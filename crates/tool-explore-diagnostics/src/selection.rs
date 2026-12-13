//! Record how the call selected and funded its files.
use crate::ExploreDiagnostics;
use serde_json::Number;

impl ExploreDiagnostics {
    pub fn set_allocation(
        &mut self,
        allowances: &[(String, usize)],
        cliffed: &[String],
        cliff_at: f64,
        pool: usize,
    ) {
        self.alloc_pool = pool;
        self.alloc_cliff_at = cliff_at;
        self.alloc_cliffed = cliffed.to_vec();
        for (path, chars) in allowances {
            if let Some(f) = self.files.iter_mut().find(|f| &f.path == path) {
                f.allowance = Some(*chars);
            }
        }
        for path in cliffed {
            if let Some(f) = self.files.iter_mut().find(|f| &f.path == path) {
                f.allowance = Some(0);
            }
        }
    }

    pub fn set_score_floor(&mut self, floor: f64, kept: usize) {
        self.score_floor = floor;
        self.stages[2] = kept;
        self.stages[3] = kept;
    }

    pub fn set_low_value_filtered(&mut self, grouped: usize, kept: usize) {
        self.stages = [grouped, kept, kept, kept];
    }

    /// Invalid observations are ignored: diagnostics cannot fail the actual explore call.
    pub fn set_max_files(&mut self, raw: f64) {
        if raw <= 0.0 {
            return;
        }
        let Some(number) = Number::from_f64(raw) else {
            return;
        };
        // Whole limits representable as u64 use integer JSON; fractional limits keep floating-point JSON.
        self.max_files = raw.to_string().parse::<u64>().map(Number::from).unwrap_or(number);
    }

    pub fn set_relevance_gate(&mut self, max_graph: f64, threshold: f64, applied: bool, kept: usize) {
        self.max_graph = max_graph;
        self.graph_gate_threshold = threshold;
        self.graph_gate_applied = applied;
        self.stages[3] = kept;
    }
}
