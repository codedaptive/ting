// codechi:test rit
//! Sibling tests of `resolve_swift_objc` (fork `resolve`, swift-objc.ts 290–298): a Swift reference takes the
//! Swift-to-Objective-C direction, an Objective-C reference the other, and any other language has no answer.
//!
//! Objective-C is not extracted by the kernel: Objective-C nodes and references here are hand-made `Language::Objc`
//! ones, each node on a line its file's text has.

use super::{resolve_swift_objc::resolve_swift_objc, SwiftObjcFramework};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// An Objective-C `playWithSong:` (Swift base `play`) and an `@objc` Swift `play` (selector `play:`).
fn bridged() -> (MemoryContext, Node, Node) {
    let objc = node(
        "method:Sources/Player.m:playWithSong::1",
        NodeKind::Method,
        "playWithSong:",
        "playWithSong:",
        "Sources/Player.m",
        Language::Objc,
        1,
    );
    let swift = node(
        "method:Sources/Play.swift:play:1",
        NodeKind::Method,
        "play",
        "play",
        "Sources/Play.swift",
        Language::Swift,
        1,
    );
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/Player.m", "- (void)playWithSong:(NSString *)s { }\n");
    ctx.add_file("Sources/Play.swift", "@objc func play(_ s: String) {}\n");
    ctx.add_node(objc.clone());
    ctx.add_node(swift.clone());
    (ctx, objc, swift)
}

fn call(name: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), "Sources/Caller", language, 1)
}

fn target(r: &UnresolvedRef, ctx: &MemoryContext) -> Option<String> {
    resolve_swift_objc(r, ctx, &SwiftObjcFramework::default()).map(|m| m.target_node_id)
}

#[test]
fn a_swift_reference_takes_the_swift_to_objc_direction() {
    let (ctx, objc, _) = bridged();
    assert_eq!(target(&call("play", Language::Swift), &ctx), Some(objc.id));
    assert_eq!(target(&call("play:", Language::Swift), &ctx), None, "a selector is not a Swift base name");
}

#[test]
fn an_objc_reference_takes_the_objc_to_swift_direction() {
    let (ctx, _, swift) = bridged();
    assert_eq!(target(&call("play:", Language::Objc), &ctx), Some(swift.id));
    assert_eq!(target(&call("play", Language::Objc), &ctx), None, "a bare name is not a selector");
}

#[test]
fn a_reference_in_any_other_language_has_no_answer() {
    // swift-objc.ts 297: `return null`.
    let (ctx, _, _) = bridged();
    for language in [Language::Kotlin, Language::Rust, Language::Typescript, Language::C] {
        for name in ["play", "play:"] {
            assert_eq!(target(&call(name, language), &ctx), None, "{language:?} {name}");
        }
    }
}
