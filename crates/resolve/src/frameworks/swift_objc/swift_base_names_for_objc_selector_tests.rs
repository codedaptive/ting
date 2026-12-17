// codechi:test zut
//! Sibling tests of `swift_base_names_for_objc_selector` (fork `swiftBaseNamesForObjcSelector`, swift-objc-bridge.ts): the
//! raw first keyword is always the first candidate, then `init` for `initWith…`, then the preposition base, then the
//! property name for a one-keyword `setX:` (swift-objc-bridge.ts 196–243; swift-objc-bridge.test.ts 100–156).

use super::swift_base_names_for_objc_selector::swift_base_names_for_objc_selector;

#[test]
fn the_raw_keyword_comes_first_then_the_fork_derivations() {
    assert_eq!(swift_base_names_for_objc_selector("initWithName:age:"), ["initWithName", "init"]);
    assert_eq!(swift_base_names_for_objc_selector("playWithSong:by:"), ["playWithSong", "play"]);
    assert_eq!(swift_base_names_for_objc_selector("objectForKey:"), ["objectForKey", "object"]);
    assert_eq!(swift_base_names_for_objc_selector("setName:"), ["setName", "name"]);
}

#[test]
fn a_selector_without_a_derivation_has_only_its_first_keyword() {
    assert_eq!(swift_base_names_for_objc_selector("play:by:"), ["play"]);
    assert_eq!(swift_base_names_for_objc_selector("tableView:didSelectRowAtIndexPath:"), ["tableView"]);
    assert_eq!(swift_base_names_for_objc_selector("imageNamed:inBundle:"), ["imageNamed"]);
}

#[test]
fn a_bare_name_or_one_keyword_selector_is_its_own_candidate() {
    // swift-objc-bridge.test.ts 101–107.
    assert_eq!(swift_base_names_for_objc_selector("play"), ["play"]);
    assert_eq!(swift_base_names_for_objc_selector("play:"), ["play"]);
}

#[test]
fn one_keyword_with_forms_and_cocoa_prepositions_add_their_base() {
    // swift-objc-bridge.test.ts 109–121 and 140–142 (the fork sorts or uses `toContain`; the order here is the fork's
    // insertion order, swift-objc-bridge.ts 211–228).
    assert_eq!(swift_base_names_for_objc_selector("playWithSong:"), ["playWithSong", "play"]);
    assert_eq!(swift_base_names_for_objc_selector("stringWithFormat:"), ["stringWithFormat", "string"]);
    assert_eq!(swift_base_names_for_objc_selector("initWithName:"), ["initWithName", "init"]);
}

#[test]
fn an_empty_or_colon_only_selector_has_no_candidate() {
    assert!(swift_base_names_for_objc_selector("").is_empty());
    assert!(swift_base_names_for_objc_selector(":").is_empty());
}
