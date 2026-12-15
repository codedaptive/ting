use super::PoolEvents;
use std::time::Duration;

/// Check three item budgets, two timeout replacements, progress and the sink's stop signal.
/// The caller supplies the observable item and duration of a replacement and the progress trace.
pub fn check<T, E: PoolEvents<T>>(
    events: &mut E,
    replacement: impl Fn(&E, &T) -> (usize, Duration),
    progress: impl Fn(&E) -> Vec<(usize, usize)>,
) {
    assert_eq!(events.budget(2), None);
    events.arrived(2);
    assert_eq!(progress(events), [(0, 2)]);
    for (item, budget) in [Duration::from_millis(20), Duration::ZERO].into_iter().enumerate() {
        assert_eq!(events.budget(item), Some(budget));
        events.late(item, budget);
        let after = budget * 3;
        let value = events.abandoned(item, after);
        assert_eq!(replacement(events, &value), (item, after));
        assert_eq!(events.take(item, value), item == 0);
    }
    assert_eq!(progress(events), [(0, 2), (0, 0), (1, 0), (1, 1), (2, 1)]);
}
