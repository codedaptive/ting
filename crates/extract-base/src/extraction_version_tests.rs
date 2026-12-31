// codechi:test zut
use super::EXTRACTION_VERSION;

#[test]
fn is_the_forks_extraction_version() {
    // `src/extraction/extraction-version.ts` at f2b04c92. Both tools read one index, so they must agree on when it
    // is stale.
    assert_eq!(EXTRACTION_VERSION, 28);
}
