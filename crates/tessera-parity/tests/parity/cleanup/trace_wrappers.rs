//! Parseable invocation numbers from wrapper-stage trace lines, sorted. Duplicates are retained so assertions can
//! detect repeated records; an invocation killed before its wrapper line is written is not counted here.
pub fn trace_wrappers(trace: &str) -> Vec<u32> {
    let mut ids: Vec<u32> = trace
        .lines()
        .filter_map(
            |line| match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["wrapper", n, _] => n.parse::<u32>().ok(),
                _ => None,
            },
        )
        .collect();
    ids.sort_unstable();
    ids
}
