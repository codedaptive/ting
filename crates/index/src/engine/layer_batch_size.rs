use std::time::Duration;

pub(crate) fn layer_batch_size(
    last: Option<(usize, Duration)>,
    time_left: Duration,
    ceiling: usize,
) -> usize {
    let Some((files, took)) = last else {
        return 1;
    };
    let per_file = took.as_nanos() / files.max(1) as u128;
    let by_cost = (time_left.as_nanos() / 10)
        .checked_div(per_file)
        .and_then(|limit| usize::try_from(limit).ok())
        .unwrap_or(ceiling);
    by_cost.min(files.saturating_mul(2)).min(ceiling).max(1)
}
