// codechi:test zut
use super::rust_attributes_before::rust_attributes_before;

// fork 4fdda779 name-matcher.ts:10272-10295
#[test]
fn zut_attributes_are_nearest_first_with_half_open_spans() {
    let code = "#[first]\n#[cfg(any(a, b))]\nmod x;";
    assert_eq!(rust_attributes_before(code, 27), vec![(9, 26), (0, 8)]);
}

// fork 4fdda779 name-matcher.ts:10276-10293
#[test]
fn zut_attribute_scan_stops_at_other_text_and_handles_nested_brackets() {
    let code = "#[old] item #[a[b]] mod x;";
    assert_eq!(rust_attributes_before(code, 20), vec![(12, 19)]);
    assert!(rust_attributes_before("other mod x;", 6).is_empty());
}
