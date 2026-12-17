// codechi:test rit
//! Sibling tests of `resolve_swift_call_to_objc` (fork `resolveSwiftCallToObjc`, swift-objc.ts 173–201;
//! swift-objc-bridge-resolver.test.ts 98–146): a Swift call's base name, after any receiver prefix, takes the first
//! Objective-C candidate, at 0.6 by `framework`.
//!
//! Objective-C is not extracted by the kernel: the Objective-C methods are hand-made `Language::Objc` nodes, each on a
//! line its file's text has.

use super::{resolve_swift_call_to_objc::resolve_swift_call_to_objc, SwiftObjcFramework};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

const CACHE_M: &str = "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key { return nil; }\n@end\n";

fn objc(name: &str, file: &str, line: u32) -> Node {
    node(&format!("method:{file}:{name}:{line}"), NodeKind::Method, name, name, file, Language::Objc, line)
}

fn swift_call(name: &str) -> UnresolvedRef {
    uref("function:Sources/Caller.swift:load", name, EdgeKind::Calls.into(), "Sources/Caller.swift", Language::Swift, 4)
}

fn answer(r: &UnresolvedRef, files: &[(&str, &str)], nodes: &[Node]) -> Option<ResolvedRef> {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
    }
    for n in nodes {
        ctx.add_node(n.clone());
    }
    resolve_swift_call_to_objc(r, &ctx, &SwiftObjcFramework::default())
}

#[test]
fn a_swift_base_name_reaches_the_objc_method_whose_selector_bridges_to_it() {
    // swift-objc-bridge-resolver.test.ts 99–114: exact target, `framework`, 0.6 (swift-objc.ts 195–200).
    let fetch = objc("fetchEntryForKey:", "Sources/Cache.m", 2);
    let r = swift_call("fetchEntry");
    assert_eq!(
        answer(&r, &[("Sources/Cache.m", CACHE_M)], std::slice::from_ref(&fetch)),
        Some(ResolvedRef::new(&r, &fetch.id, 0.6, ResolvedBy::Framework))
    );
}

#[test]
fn the_with_form_reaches_its_base_name() {
    // swift-objc-bridge-resolver.test.ts 129–137: Swift `play(song:)` → `playWithSong:`.
    let play = objc("playWithSong:", "Sources/Player.m", 1);
    let r = swift_call("play");
    let got = answer(&r, &[("Sources/Player.m", "- (void)playWithSong:(NSString *)s { }\n")], std::slice::from_ref(&play));
    assert_eq!(got.map(|m| m.target_node_id), Some(play.id));
}

#[test]
fn a_receiver_prefix_is_stripped_at_the_last_dot() {
    // swift-objc.ts 177–181.
    let fetch = objc("fetchEntryForKey:", "Sources/Cache.m", 2);
    for name in ["cache.fetchEntry", "self.store.cache.fetchEntry"] {
        let r = swift_call(name);
        assert_eq!(
            answer(&r, &[("Sources/Cache.m", CACHE_M)], std::slice::from_ref(&fetch)),
            Some(ResolvedRef::new(&r, &fetch.id, 0.6, ResolvedBy::Framework)),
            "{name}"
        );
    }
}

#[test]
fn of_several_candidates_the_first_by_file_is_the_answer() {
    // swift-objc.ts 193: `candidates[0]`, with the Tessera file-then-line order.
    let in_b = objc("playWithSong:", "Sources/B.m", 1);
    let in_a = objc("play:", "Sources/A.m", 1);
    let got = answer(
        &swift_call("play"),
        &[("Sources/A.m", "- (void)play:(id)s { }\n"), ("Sources/B.m", "- (void)playWithSong:(id)s { }\n")],
        &[in_b, in_a.clone()],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(in_a.id));
}

#[test]
fn a_name_no_objc_selector_bridges_to_has_no_answer() {
    // swift-objc-bridge-resolver.test.ts 139–146.
    let unrelated = objc("unrelated:thing:", "Sources/X.m", 1);
    let got = answer(
        &swift_call("completelyDifferent"),
        &[("Sources/X.m", "- (void)unrelated:(id)a thing:(id)b { }\n")],
        &[unrelated],
    );
    assert_eq!(got, None);
}

#[test]
fn a_generic_cocoa_name_has_no_answer() {
    // swift-objc-bridge-resolver.test.ts 116–127.
    let init = objc("initWithFrame:", "Sources/View.m", 1);
    let got = answer(&swift_call("init"), &[("Sources/View.m", "- (id)initWithFrame:(CGRect)f { return nil; }\n")], &[init]);
    assert_eq!(got, None);
}

#[test]
fn an_empty_index_has_no_answer() {
    assert_eq!(answer(&swift_call("fetchEntry"), &[], &[]), None);
}
