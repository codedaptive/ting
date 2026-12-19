// codechi:test zut
use std::time::Duration;

use super::layer_batch_size;

#[test]
fn layer_batch_size_limits_growth_and_commit_cost() {
    for (last, left, ceiling, expected) in [
        (None, 1200, 200, 1),
        (Some((1, 1)), 1200, 200, 2),
        (Some((8, 80)), 1200, 200, 12),
        (Some((100, 1)), 1200, 200, 200),
        (Some((150, 1)), 1200, 200, 200),
        (Some((10, 100)), 50, 200, 1),
        (Some((8, 80)), 0, 200, 1),
        (Some((4, 0)), 1200, 200, 8),
    ] {
        assert_eq!(
            layer_batch_size(
                last.map(|(files, secs)| (files, Duration::from_secs(secs))),
                Duration::from_secs(left),
                ceiling,
            ),
            expected,
            "last={last:?}, left={left}, ceiling={ceiling}"
        );
    }
}
