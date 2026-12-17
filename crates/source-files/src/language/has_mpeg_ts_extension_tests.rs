// codechi:test zut
use super::has_mpeg_ts_extension;

#[test]
fn is_the_ts_extension_in_any_case() {
    assert!(has_mpeg_ts_extension("testdata/clip.ts"));
    assert!(has_mpeg_ts_extension("CLIP.TS"));
    assert!(has_mpeg_ts_extension("a.ts"));
}

#[test]
fn needs_a_name_before_it() {
    assert!(!has_mpeg_ts_extension(".ts"));
    assert!(!has_mpeg_ts_extension("a.tsx"));
    assert!(!has_mpeg_ts_extension("a.mts"));
}
