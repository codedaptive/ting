// codechi:test zut
use super::SourceStat;

#[test]
fn compares_by_size_and_time() {
    let a = SourceStat { size: 1, modified_at: 2 };
    assert_eq!(a, SourceStat { size: 1, modified_at: 2 });
    assert_ne!(a, SourceStat { size: 1, modified_at: 3 });
}
