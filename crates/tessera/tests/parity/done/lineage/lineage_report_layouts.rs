use super::LineageRun;

pub(crate) fn lineage_report_layouts(runs: &[LineageRun]) -> Vec<&'static str> {
    ["plain", "sparse", "given"]
        .into_iter()
        .filter(|&layout| runs.iter().any(|run| run.fact("layout") == layout))
        .collect()
}
