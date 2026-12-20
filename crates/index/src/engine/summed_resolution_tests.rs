// codechi:test rit
use std::collections::BTreeMap;

use super::summed_resolution::summed_resolution;
use ::resolve::store_driver::StoreResolution;
use ::resolve_base::types::ResolutionStats;
use ::store::GraphCounts;

fn first() -> StoreResolution {
    StoreResolution {
        stats: ResolutionStats {
            total: 10,
            resolved: 7,
            unresolved: 3,
            by_method: BTreeMap::from([("exact".to_string(), 4), ("import".to_string(), 3)]),
        },
        stopped: false,
        edges: 11,
        duplicate_edges: 2,
        dropped_edges: 1,
        deleted: 7,
        parked: 3,
        counts: GraphCounts { nodes: 100, edges: 200, files: 10, pending_references: 5 },
    }
}

fn second() -> StoreResolution {
    StoreResolution {
        stats: ResolutionStats {
            total: 20,
            resolved: 13,
            unresolved: 7,
            by_method: BTreeMap::from([("import".to_string(), 10), ("qualified".to_string(), 3)]),
        },
        stopped: true,
        edges: 30,
        duplicate_edges: 5,
        dropped_edges: 4,
        deleted: 13,
        parked: 6,
        counts: GraphCounts { nodes: 101, edges: 222, files: 11, pending_references: 0 },
    }
}

#[test]
fn every_count_is_the_two_passes_sum_and_the_sizes_are_the_second_passes() {
    for (a, b, expected) in [(false, false, false), (true, false, true), (true, true, true)] {
        let left = StoreResolution { stopped: a, ..first() };
        let right = StoreResolution { stopped: b, ..second() };
        assert_eq!(summed_resolution(&left, right).stopped, expected, "first={a}, second={b}");
    }
    let both = summed_resolution(&first(), second());
    assert_eq!(
        both,
        StoreResolution {
            stats: ResolutionStats {
                total: 30,
                resolved: 20,
                unresolved: 10,
                by_method: BTreeMap::from([
                    ("exact".to_string(), 4),
                    ("import".to_string(), 13),
                    ("qualified".to_string(), 3),
                ]),
            },
            stopped: true,
            edges: 41,
            duplicate_edges: 7,
            dropped_edges: 5,
            deleted: 20,
            parked: 9,
            counts: GraphCounts { nodes: 101, edges: 222, files: 11, pending_references: 0 },
        }
    );
}
