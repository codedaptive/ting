// codechi:test zit
use super::RawStrings;

#[test]
fn a_source_without_raw_literals_is_its_own_mask() {
    let units: Vec<u16> = "int x = 1;".encode_utf16().collect();
    let raw = RawStrings::mask(&units);
    assert_eq!(raw.masked, units);
    assert_eq!(raw.original, units);
    assert!(raw.spans.is_empty());
}
