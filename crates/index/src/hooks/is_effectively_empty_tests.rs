// codechi:test zut
use super::is_effectively_empty::is_effectively_empty;

#[test]
fn only_shebangs_and_blank_lines() {
    assert!(is_effectively_empty("#!/bin/sh\n\n  \n"));
    assert!(is_effectively_empty(""));
    assert!(!is_effectively_empty("#!/bin/sh\necho x\n"));
    assert!(!is_effectively_empty("#!/bin/sh\n# a comment\n"));
}
