// codechi:test rit
use std::path::Path;

use super::NoSearchSink;
use ::search::search::SearchSink;

#[test]
fn every_call_is_accepted() {
    let mut sink = NoSearchSink;
    assert_eq!(sink.rebuild(&[]), Ok(()));
    assert_eq!(sink.begin(), Ok(()));
    assert_eq!(sink.replace_file("a.rs", &[]), Ok(()));
    assert_eq!(sink.remove_file("a.rs"), Ok(()));
    assert_eq!(sink.commit(), Ok(()));
    assert_eq!(sink.discard(Path::new("/tmp/x.db")), Ok(()));
}
