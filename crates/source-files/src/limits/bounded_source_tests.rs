// codechi:test zit
use super::{BoundedSource, SourceStat};

#[test]
fn an_oversize_source_carries_no_bytes() {
    let source = BoundedSource { stat: SourceStat { size: 2_000_000, modified_at: 0 }, bytes: None };
    assert!(source.bytes.is_none());
    assert_eq!(source.clone(), source);
}
