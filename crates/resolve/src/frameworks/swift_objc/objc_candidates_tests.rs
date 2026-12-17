// codechi:test rit
//! Sibling tests of `objc_candidates` (fork `buildObjcMap`, swift-objc.ts 50–53 and 76–142): the indexed Objective-C
//! methods under each Swift base name their selector bridges to, without the selector's own bare name or a generic
//! Cocoa name. Candidates are ordered by file path then start line, stably on ties. Each lookup enumerates methods;
//! the map is reused only when the ordered snapshot matches, and `clear_caches` empties it. The fork instead caches
//! once per context in a `WeakMap`. These tests inspect the port's cache directly.
//!
//! Objective-C is not extracted by the kernel: every Objective-C method here is a hand-made `Language::Objc` node, on a
//! line its file's text has.

use std::collections::BTreeMap;

use super::{objc_candidates::objc_candidates, SwiftObjcFramework};
use ::resolve_base::context::MemoryContext;
use crate::frameworks::FrameworkResolver;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn objc(name: &str, file: &str, line: u32) -> Node {
    node(&format!("method:{file}:{name}:{line}"), NodeKind::Method, name, name, file, Language::Objc, line)
}

fn ctx(files: &[(&str, &str)], nodes: &[Node]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
    }
    for n in nodes {
        ctx.add_node(n.clone());
    }
    ctx
}

fn ids(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

/// A candidate list no real selector produces, written into the cached map to see whether a lookup rebuilt it.
fn plant_sentinel(framework: &SwiftObjcFramework) -> Node {
    let sentinel = objc("zzSentinelWithKey:", "Sources/Sentinel.m", 1);
    framework.objc_cache.lock().unwrap().1.insert("zzSentinel".into(), vec![sentinel.clone()]);
    sentinel
}

#[test]
fn an_indexed_objc_method_is_a_candidate_for_its_bridged_base_name() {
    // swift-objc.ts 121–138; swift-objc-bridge-resolver.test.ts 99–114 (`fetchEntry` → `fetchEntryForKey:`).
    let fetch = objc("fetchEntryForKey:", "Sources/Cache.m", 2);
    let c = ctx(
        &[("Sources/Cache.m", "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key { return nil; }\n@end\n")],
        std::slice::from_ref(&fetch),
    );
    let framework = SwiftObjcFramework::default();
    assert_eq!(objc_candidates("fetchEntry", &c, &framework), [fetch.clone()]);
    assert_eq!(objc_candidates("fetchEntryForKey", &c, &framework), [fetch], "the raw keyword of a selector");
}

#[test]
fn a_method_in_a_file_the_index_does_not_hold_is_not_a_candidate() {
    let fetch = objc("fetchEntryForKey:", "Sources/Cache.m", 1);
    let mut c = ctx(&[], std::slice::from_ref(&fetch));
    c.add_disk_file("Sources/Cache.m", "- (id)fetchEntryForKey:(NSString *)key { return nil; }\n");
    assert!(objc_candidates("fetchEntry", &c, &SwiftObjcFramework::default()).is_empty());
}

#[test]
fn only_objc_methods_are_candidates() {
    // swift-objc.ts 121–123: `getNodesByKind('method')` filtered to `objc`.
    let swift = node(
        "method:Sources/Cache.swift:fetchEntryForKey::1",
        NodeKind::Method,
        "fetchEntryForKey:",
        "fetchEntryForKey:",
        "Sources/Cache.swift",
        Language::Swift,
        1,
    );
    let function = node(
        "function:Sources/Cache.m:fetchEntryForKey::1",
        NodeKind::Function,
        "fetchEntryForKey:",
        "fetchEntryForKey:",
        "Sources/Cache.m",
        Language::Objc,
        1,
    );
    let c = ctx(
        &[
            ("Sources/Cache.swift", "func fetchEntryForKey(_ k: String) {}\n"),
            ("Sources/Cache.m", "id fetchEntryForKey(NSString *k) { return nil; }\n"),
        ],
        &[swift, function],
    );
    assert!(objc_candidates("fetchEntry", &c, &SwiftObjcFramework::default()).is_empty());
}

#[test]
fn a_generic_cocoa_base_name_has_no_candidates_but_the_selectors_own_keyword_does() {
    // swift-objc.ts 76–114 and 131–134; swift-objc-bridge-resolver.test.ts 116–127.
    let init = objc("initWithFrame:", "Sources/View.m", 1);
    let count = objc("countOfItems:", "Sources/View.m", 2);
    let c = ctx(
        &[(
            "Sources/View.m",
            "- (id)initWithFrame:(CGRect)f { return nil; }\n- (NSInteger)countOfItems:(id)x { return 0; }\n",
        )],
        &[init.clone(), count.clone()],
    );
    let framework = SwiftObjcFramework::default();
    assert!(objc_candidates("init", &c, &framework).is_empty());
    assert!(objc_candidates("count", &c, &framework).is_empty());
    assert_eq!(objc_candidates("initWithFrame", &c, &framework), [init]);
    assert_eq!(objc_candidates("countOfItems", &c, &framework), [count]);
}

#[test]
fn a_bare_objc_method_name_is_not_its_own_candidate() {
    // swift-objc.ts 127–130: the base name equal to a colon-less method name is left to ordinary matching.
    let play = objc("play", "Sources/Play.m", 1);
    let c = ctx(&[("Sources/Play.m", "- (void)play { }\n")], &[play]);
    assert!(objc_candidates("play", &c, &SwiftObjcFramework::default()).is_empty());
}

#[test]
fn candidates_are_ordered_by_file_path_whatever_the_index_order() {
    let in_b = objc("playWithSong:", "Sources/B.m", 1);
    let in_a = objc("play:", "Sources/A.m", 3);
    let c = ctx(
        &[
            ("Sources/A.m", "@implementation A\n\n- (void)play:(id)s { }\n"),
            ("Sources/B.m", "- (void)playWithSong:(id)s { }\n"),
        ],
        &[in_b.clone(), in_a.clone()],
    );
    assert_eq!(ids(objc_candidates("play", &c, &SwiftObjcFramework::default())), [in_a.id, in_b.id]);
}

#[test]
fn candidates_in_one_file_are_ordered_by_line_whatever_the_index_order() {
    let early = objc("playWithSong:", "Sources/A.m", 1);
    let late = objc("play:", "Sources/A.m", 3);
    let c = ctx(
        &[("Sources/A.m", "- (void)playWithSong:(id)s { }\n\n- (void)play:(id)s { }\n")],
        &[late.clone(), early.clone()],
    );
    assert_eq!(ids(objc_candidates("play", &c, &SwiftObjcFramework::default())), [early.id, late.id]);
}

#[test]
fn candidates_on_one_line_of_one_file_keep_the_index_order() {
    let play = objc("play:", "Sources/A.m", 1);
    let play_with = objc("playWithSong:", "Sources/A.m", 1);
    let files = [("Sources/A.m", "- (void)play:(id)s { } - (void)playWithSong:(id)s { }\n")];
    let first_play = ctx(&files, &[play.clone(), play_with.clone()]);
    let first_play_with = ctx(&files, &[play_with.clone(), play.clone()]);
    assert_eq!(
        ids(objc_candidates("play", &first_play, &SwiftObjcFramework::default())),
        [play.id.clone(), play_with.id.clone()]
    );
    assert_eq!(
        ids(objc_candidates("play", &first_play_with, &SwiftObjcFramework::default())),
        [play_with.id, play.id]
    );
}

#[test]
fn a_repeat_lookup_on_the_same_context_reuses_the_built_map() {
    let play = objc("play:", "Sources/A.m", 1);
    let c = ctx(&[("Sources/A.m", "- (void)play:(id)s { }\n")], std::slice::from_ref(&play));
    let framework = SwiftObjcFramework::default();
    assert_eq!(objc_candidates("play", &c, &framework), [play.clone()]);
    let sentinel = plant_sentinel(&framework);
    assert_eq!(objc_candidates("zzSentinel", &c, &framework), [sentinel], "the map was rebuilt");
    assert_eq!(objc_candidates("play", &c, &framework), [play]);
}

#[test]
fn a_lookup_on_another_context_replaces_the_map_and_answers_by_its_own_nodes() {
    // Same file name, the method on another line, so the node IDs differ.
    let first = objc("play:", "Sources/A.m", 3);
    let second = objc("play:", "Sources/A.m", 1);
    let one = ctx(&[("Sources/A.m", "@implementation A\n\n- (void)play:(id)s { }\n")], std::slice::from_ref(&first));
    let two = ctx(&[("Sources/A.m", "- (void)play:(id)s { }\n")], std::slice::from_ref(&second));
    let framework = SwiftObjcFramework::default();
    assert_eq!(objc_candidates("play", &one, &framework), [first.clone()]);
    plant_sentinel(&framework);
    assert_eq!(objc_candidates("play", &two, &framework), [second.clone()]);
    assert!(objc_candidates("zzSentinel", &two, &framework).is_empty(), "the first context's map was kept");
    assert_eq!(objc_candidates("play", &one, &framework), [first], "the second context's answer leaked");
}

#[test]
fn clear_caches_empties_the_cached_map() {
    let play = objc("play:", "Sources/A.m", 1);
    let c = ctx(&[("Sources/A.m", "- (void)play:(id)s { }\n")], std::slice::from_ref(&play));
    let framework = SwiftObjcFramework::default();
    assert_eq!(objc_candidates("play", &c, &framework), [play.clone()]);
    plant_sentinel(&framework);
    framework.clear_caches();
    assert_eq!(framework.objc_cache.lock().unwrap().1, BTreeMap::new());
    assert!(objc_candidates("zzSentinel", &c, &framework).is_empty());
    assert_eq!(objc_candidates("play", &c, &framework), [play], "a lookup after clearing rebuilds the map");
}
