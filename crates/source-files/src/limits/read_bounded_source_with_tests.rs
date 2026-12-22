// codechi:test zut
use std::path::Path;

use super::{read_bounded_source_with, BoundedSource, SourceStat};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn maps_source_times_and_bounds_bytes() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("large".into(), vec![0; 1_048_577]));
    for (name, time, size, modified_at, bytes) in [
        ("ten.txt", None, 10, 0, Some(b"0123456789".to_vec())),
        ("large", Some(42), 1_048_577, 42, None),
    ] {
        let files = MemoryFileSource::from_fixture(root, &fixture, time, true);
        assert_eq!(
            read_bounded_source_with(&files, &root.join(name)),
            Ok(BoundedSource { stat: SourceStat { size, modified_at }, bytes }),
            "{name}"
        );
    }
}
