// codechi:test rit
//! Sibling tests of `resolve_objc_call_to_swift` (fork `resolveObjcCallToSwift`, swift-objc.ts 213–246;
//! swift-objc-bridge-resolver.test.ts 149–203): an Objective-C selector, after any receiver prefix, must hold a ':';
//! each Swift base name it derives, in order, is looked up among Swift methods and functions, and the first whose
//! declaration window is `@objc`-exposed is the answer, at 0.6 by `framework`.
//!
//! Objective-C is not extracted by the kernel: the Objective-C call is a hand-made `Language::Objc` reference. The Swift
//! nodes are hand-made too, each on a line its file's text has.

use super::resolve_objc_call_to_swift::resolve_objc_call_to_swift;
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

fn swift(kind: NodeKind, name: &str, file: &str, line: u32) -> Node {
    node(&format!("{}:{file}:{name}:{line}", kind.as_str()), kind, name, name, file, Language::Swift, line)
}

fn objc_call(selector: &str) -> UnresolvedRef {
    uref("method:Sources/Caller.m:drawChart", selector, EdgeKind::Calls.into(), "Sources/Caller.m", Language::Objc, 2)
}

fn answer(r: &UnresolvedRef, files: &[(&str, &str)], nodes: &[Node]) -> Option<ResolvedRef> {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
    }
    for n in nodes {
        ctx.add_node(n.clone());
    }
    resolve_objc_call_to_swift(r, &ctx)
}

fn target(r: &UnresolvedRef, files: &[(&str, &str)], nodes: &[Node]) -> Option<String> {
    answer(r, files, nodes).map(|m| m.target_node_id)
}

#[test]
fn an_exposed_swift_method_is_reached_at_point_six_by_framework() {
    // swift-objc-bridge-resolver.test.ts 150–166; swift-objc.ts 236–241.
    let animate = swift(NodeKind::Method, "animate", "Sources/Chart.swift", 3);
    let r = objc_call("animateWithXAxisDuration:yAxisDuration:");
    let files = [(
        "Sources/Chart.swift",
        "import UIKit\nclass Chart {\n    @objc open func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n}\n",
    )];
    assert_eq!(
        answer(&r, &files, std::slice::from_ref(&animate)),
        Some(ResolvedRef::new(&r, &animate.id, 0.6, ResolvedBy::Framework))
    );
}

#[test]
fn an_unexposed_swift_method_is_not_reached() {
    // swift-objc-bridge-resolver.test.ts 168–181.
    let animate = swift(NodeKind::Method, "animate", "Sources/Chart.swift", 1);
    let files = [("Sources/Chart.swift", "func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")];
    assert_eq!(target(&objc_call("animateWithXAxisDuration:yAxisDuration:"), &files, &[animate]), None);
}

#[test]
fn an_exposed_swift_function_is_reached_and_a_property_is_not() {
    // swift-objc.ts 232: `method` or `function` only.
    let function = swift(NodeKind::Function, "name", "Sources/Person.swift", 1);
    let files = [("Sources/Person.swift", "@objc func name() {}\n")];
    assert_eq!(target(&objc_call("setName:"), &files, std::slice::from_ref(&function)), Some(function.id));
    let property = swift(NodeKind::Property, "name", "Sources/Person.swift", 1);
    let files = [("Sources/Person.swift", "@objc var name: String = \"\"\n")];
    assert_eq!(target(&objc_call("setName:"), &files, &[property]), None);
}

#[test]
fn a_namesake_in_another_language_is_not_a_swift_target_even_beside_an_objc_word() {
    // swift-objc.ts 232: `n.language === 'swift'`. The Objective-C method is hand-made; its comment holds `@objc`.
    let objc = node(
        "method:Sources/Play.m:play:2",
        NodeKind::Method,
        "play",
        "play",
        "Sources/Play.m",
        Language::Objc,
        2,
    );
    let files = [("Sources/Play.m", "// @objc bridged\n- (void)play { }\n")];
    assert_eq!(target(&objc_call("play:"), &files, &[objc]), None);
}

#[test]
fn the_raw_first_keyword_is_tried_before_its_derived_base_name() {
    // swift-objc.ts 228–229 with swift-objc-bridge.ts 210–211: the raw keyword is the first candidate.
    let raw = swift(NodeKind::Method, "playWithSong", "Sources/Player.swift", 1);
    let base = swift(NodeKind::Method, "play", "Sources/Player.swift", 2);
    let files = [("Sources/Player.swift", "@objc func playWithSong(_ s: String) {}\n@objc func play(song: String) {}\n")];
    assert_eq!(target(&objc_call("playWithSong:"), &files, &[base, raw.clone()]), Some(raw.id));
}

#[test]
fn an_unexposed_raw_name_falls_back_to_the_derived_base_name() {
    let raw = swift(NodeKind::Method, "playWithSong", "Sources/Player.swift", 1);
    let base = swift(NodeKind::Method, "play", "Sources/Player.swift", 2);
    let files = [("Sources/Player.swift", "func playWithSong(_ s: String) {}\n@objc func play(song: String) {}\n")];
    assert_eq!(target(&objc_call("playWithSong:"), &files, &[raw, base.clone()]), Some(base.id));
}

#[test]
fn an_init_selector_reaches_the_exposed_swift_init() {
    // swift-objc-bridge-resolver.test.ts 183–194.
    let init = swift(NodeKind::Method, "init", "Sources/Person.swift", 2);
    let files = [("Sources/Person.swift", "class Person: NSObject {\n    @objc init(name: String, age: Int) {}\n}\n")];
    assert_eq!(target(&objc_call("initWithName:age:"), &files, std::slice::from_ref(&init)), Some(init.id));
}

#[test]
fn of_two_namesakes_the_first_exposed_one_is_the_answer() {
    // swift-objc.ts 233–242: the first match whose window is exposed returns.
    let hidden = swift(NodeKind::Method, "play", "Sources/A.swift", 1);
    let exposed = swift(NodeKind::Method, "play", "Sources/B.swift", 1);
    let later = swift(NodeKind::Method, "play", "Sources/C.swift", 1);
    let files = [
        ("Sources/A.swift", "func play(_ s: String) {}\n"),
        ("Sources/B.swift", "@objc func play(_ s: String) {}\n"),
        ("Sources/C.swift", "@objc func play(_ s: String) {}\n"),
    ];
    assert_eq!(target(&objc_call("play:"), &files, &[hidden, exposed.clone(), later]), Some(exposed.id));
}

#[test]
fn a_receiver_prefix_is_stripped_at_the_last_dot() {
    // swift-objc.ts 221–223: `[obj foo:bar:]` reaches the resolver as `obj.foo:bar:`.
    let fetch = swift(NodeKind::Method, "fetchEntry", "Sources/Cache.swift", 1);
    let files = [("Sources/Cache.swift", "@objc func fetchEntry(forKey k: String) {}\n")];
    for selector in ["cache.fetchEntryForKey:", "self.store.cache.fetchEntryForKey:"] {
        assert_eq!(target(&objc_call(selector), &files, std::slice::from_ref(&fetch)), Some(fetch.id.clone()), "{selector}");
    }
}

#[test]
fn a_name_without_a_colon_is_not_a_selector() {
    // swift-objc.ts 225–226, also after the receiver prefix is stripped.
    let play = swift(NodeKind::Method, "play", "Sources/Play.swift", 1);
    let files = [("Sources/Play.swift", "@objc func play(_ s: String) {}\n")];
    for name in ["play", "player.play", ""] {
        assert_eq!(target(&objc_call(name), &files, std::slice::from_ref(&play)), None, "{name:?}");
    }
}

#[test]
fn a_selector_with_no_swift_namesake_has_no_answer() {
    // swift-objc-bridge-resolver.test.ts 196–203.
    assert_eq!(target(&objc_call("someUnknownThing:"), &[], &[]), None);
}
