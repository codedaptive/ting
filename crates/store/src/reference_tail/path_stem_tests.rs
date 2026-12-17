// codechi:test zut
//! `path_stem`.

use super::path_stem::path_stem;

#[test]
fn the_stem_is_the_last_segment_up_to_its_first_dot() {
    assert_eq!(path_stem("./pages/Team"), "Team");
    assert_eq!(path_stem("a/b.dart"), "b");
    assert_eq!(path_stem("src/types.d.ts"), "types");
    assert_eq!(path_stem("cfg/.eslintrc.js"), ".eslintrc");
    assert_eq!(path_stem("./pages/Settings/"), "Settings");
    assert_eq!(path_stem("Team"), "Team");
}

#[test]
fn a_segment_of_dots_or_nothing_has_no_stem() {
    assert_eq!(path_stem(".."), "");
    assert_eq!(path_stem("a/."), "");
    assert_eq!(path_stem("a/"), "a");
    assert_eq!(path_stem("/"), "");
    assert_eq!(path_stem(""), "");
}

#[test]
fn a_leading_multibyte_character_is_skipped_whole() {
    assert_eq!(path_stem("x/é.rs"), "é");
    assert_eq!(path_stem("x/éa.b.rs"), "éa");
}
