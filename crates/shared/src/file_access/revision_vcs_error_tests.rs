// codechi:test zut
use crate::FileSourceError::Io;
use super::revision_vcs_error::revision_vcs_error;

#[test]
fn keeps_the_debug_text() {
    assert_eq!(revision_vcs_error("boom"), Io("\"boom\"".into()));
}
