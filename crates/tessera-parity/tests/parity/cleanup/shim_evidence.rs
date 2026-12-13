//! Panic evidence for inspection tests; declare after TestDir so its trace is captured before sandbox removal.
//! The inspection tests exercise this test-only guard alongside the fixture.
use std::path::PathBuf;

pub struct ShimEvidence {
    pub root: PathBuf,
}
