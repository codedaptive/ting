// codechi:test rit
//! The Swift ↔ Objective-C bridge resolver (fork `src/resolution/frameworks/swift-objc.ts` and the reverse and exposure
//! rules of `src/resolution/swift-objc-bridge.ts`). Ported from `swift-objc-bridge-resolver.test.ts` (63–204),
//! `swift-objc-bridge.test.ts` (100–156 and 174–190: the reverse map and the exposure rules only; the forward
//! selector builders are not consumed by the resolver and are not ported), `framework-edge-name.test.ts` (50–56) and
//! `objc-same-name-protocol.test.ts` (54–59, as the Swift side's refusal to answer an Objective-C reference).
//!
//! Objective-C is not bound by the kernel here: its methods, classes and calls are hand-made nodes and references with
//! `Language::Objc`. Each Swift node written by hand is Swift; the kernel's Swift nodes are used where the test runs
//! through the driver.
//!
//! The fork's `objc-same-name-protocol` extraction half (`implements` from an Objective-C header) is not tested
//! here. Here the modelled header's `implements` reference is written by hand; the Swift side's refusal and the
//! same-header protocol choice are tested.
//!
//! The behaviour is reached through the framework trait (`FrameworkResolver::resolve`), the driver (`ReferenceResolver`
//! over a `Project`, or a `MemoryContext`) and the store (`store_run`, `store_run_with_refs`). No private helper is
//! imported: the sibling unit tests of `swift_objc` cover its private helpers.
//!
//! Every hand-made node claims a line its file's text has, except where a test says it models an unread file.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve::driver::ReferenceResolver;
use ::resolve::frameworks::FrameworkRegistry;
use ::resolve::frameworks::FrameworkResolver;
use ::resolve::rust::RustMemo;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

use crate::frameworks_support::{
    hand_node, reference, store_edges, store_run, store_run_with_refs, Project,
};

/// A modelled Swift caller of the Objective-C `fetchEntryForKey:`, on line 4.
const SWIFT_CALLER: &str = "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n}\n";
/// A modelled Objective-C implementation of `fetchEntryForKey:`.
const CACHE_M: &str = "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key {\n    return nil;\n}\n@end\n";
/// A Swift class whose `@objc` method the Objective-C selector `animateWithXAxisDuration:yAxisDuration:` reaches.
const CHART: &str = "import UIKit\nclass Chart {\n    @objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n}\n";
const ANIMATE_SELECTOR: &str = "animateWithXAxisDuration:yAxisDuration:";
/// A modelled Objective-C header in the shape of the fork's `objc-same-name-protocol` case: the protocol on line 1, the
/// class that conforms to it on line 3 (its `<SDDiskCache>` at column 35), and a second `SDDiskCache` interface on
/// line 5. The same text is written again as a copy of the header elsewhere in the index.
const SD_HEADER: &str = "@protocol SDDiskCache <NSObject>\n@end\n@interface SDDiskCache : NSObject <SDDiskCache>\n@end\n@interface SDDiskCache ()\n@end\n";
/// A Swift file that imports SwiftUI, so the Swift framework is applicable beside the Objective-C header.
const SWIFTUI_SOURCE: &str = "import SwiftUI\n\nstruct ContentView: View {\n    var body: some View { Text(\"x\") }\n}\n";
/// A modelled Objective-C header declaring `Cache` on line 1.
const CACHE_H: &str = "@interface Cache : NSObject\n- (id)fetchEntryForKey:(NSString *)key;\n@end\n";
/// A modelled Objective-C caller: `drawChart` on line 3 sends `animateWithXAxisDuration:yAxisDuration:` on line 4.
const CALLER_M: &str = "#import \"App-Swift.h\"\n@implementation Caller\n- (void)drawChart {\n    [self animateWithXAxisDuration:1 yAxisDuration:1];\n}\n@end\n";
/// `play:` on line 9 of `Sources/A.m`.
const PLAY_ON_NINE: &str = "@implementation A\n\n\n\n\n\n\n\n- (void)play:(id)s { }\n@end\n";
/// `play:` on line 2 of `Sources/A.m`.
const PLAY_ON_TWO: &str = "@implementation A\n- (void)play:(id)s { }\n@end\n";
/// `playWithSong:` on line 5 of `Sources/B.m`.
const PLAY_WITH_SONG_ON_FIVE: &str = "@implementation B\n\n\n\n- (void)playWithSong:(id)s { }\n@end\n";

fn objc_method(name: &str, file: &str, line: u32) -> Node {
    hand_node(NodeKind::Method, name, name, file, Language::Objc, line)
}

fn swift_method(name: &str, file: &str, line: u32) -> Node {
    hand_node(NodeKind::Method, name, name, file, Language::Swift, line)
}

fn bridge() -> std::sync::Arc<dyn FrameworkResolver> {
    FrameworkRegistry::default()
        .get("swift-objc-bridge")
        .expect("the bridge resolver")
}

/// The bridge's answer to `name` written in `language` from `file`: `file:name` and the confidence, or nothing.
fn bridge_answer(name: &str, language: Language, file: &str, ctx: &MemoryContext) -> Option<(String, f64)> {
    let r = reference("fn:caller", name, ReferenceKind::Edge(EdgeKind::Calls), language, file, 1);
    let found = bridge().resolve(&r, ctx, &RustMemo::default())?;
    let node = ctx.get_node_by_id(&found.target_node_id)?;
    Some((format!("{}:{}", node.file_path, node.name), found.confidence))
}

/// The bridge's answer to `name` written in `language` from `file`, by the target's node ID and the confidence.
fn bridge_target(
    bridge: &dyn FrameworkResolver,
    name: &str,
    language: Language,
    file: &str,
    ctx: &MemoryContext,
) -> Option<(String, f64)> {
    let r = reference("fn:caller", name, ReferenceKind::Edge(EdgeKind::Calls), language, file, 1);
    let found = bridge.resolve(&r, ctx, &RustMemo::default())?;
    Some((found.target_node_id, found.confidence))
}

/// The bridge's answer by node ID, when the index holds `files` and `nodes`. A Swift or Objective-C caller is written
/// from its own file.
fn answer_in(files: &[(&str, &str)], nodes: &[Node], name: &str, language: Language) -> Option<(String, f64)> {
    let ctx = with_nodes(files, nodes.to_vec());
    let from = match language {
        Language::Objc => "Sources/Caller.m",
        _ => "Sources/Caller.swift",
    };
    let bridge = bridge();
    bridge_target(bridge.as_ref(), name, language, from, &ctx)
}

fn with_nodes(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// A reference the modelled Objective-C header makes: the class `from` conforms to the protocol of its own name, with
/// the name written after `<` at column 35 of `line`.
fn objc_conforms(from: &str, line: u32) -> UnresolvedRef {
    let mut r = reference(
        from,
        "SDDiskCache",
        ReferenceKind::Edge(EdgeKind::Implements),
        Language::Objc,
        "Sources/SDDiskCache.h",
        line,
    );
    r.column = 35;
    r
}

#[test]
fn the_bridge_is_not_detected_by_swift_alone() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", "");
    assert_eq!(bridge().detect(&ctx), Ok(false));
}

#[test]
fn the_bridge_is_detected_by_swift_and_an_objc_implementation() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", "");
    ctx.add_file("B.m", "");
    assert_eq!(bridge().detect(&ctx), Ok(true));
}

#[test]
fn the_bridge_is_detected_by_swift_and_an_objc_plus_plus_implementation() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", "");
    ctx.add_file("B.mm", "");
    assert_eq!(bridge().detect(&ctx), Ok(true));
}

#[test]
fn the_bridge_is_not_detected_by_an_objc_header_alone() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", "");
    ctx.add_file("B.h", "");
    assert_eq!(bridge().detect(&ctx), Ok(false));
}

#[test]
fn the_bridge_detection_reads_the_index_and_not_the_disk() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", "");
    ctx.add_disk_file("B.m", "");
    assert_eq!(bridge().detect(&ctx), Ok(false));
}

#[test]
fn the_bridge_claims_selector_shaped_names_only() {
    let bridge = bridge();
    assert!(bridge.claims_reference("fooWithBar:"));
    assert!(bridge.claims_reference("tableView:didSelectRowAtIndexPath:"));
    assert!(bridge.claims_reference("setName:"));
    assert!(!bridge.claims_reference("foo"));
    assert!(!bridge.claims_reference("init"));
}

#[test]
fn part_b_default_registry_contains_the_bridge() {
    let default = FrameworkRegistry::default();
    assert!(
        default.get("swift-objc-bridge").is_some(),
        "the default registry holds no swift-objc-bridge resolver"
    );
}

#[test]
fn a_swift_call_reaches_the_objc_method_its_bridged_base_name_names() {
    let built = Project::new()
        .src("Sources/Caller.swift", "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n}\n")
        .indexed("Sources/Cache.h", CACHE_H)
        .node(hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1))
        .indexed("Sources/Cache.m", "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key {\n    return nil;\n}\n@end\n")
        .node(objc_method("fetchEntryForKey:", "Sources/Cache.m", 2))
        .build();
    assert_eq!(built.targets("load", EdgeKind::Calls), ["Sources/Cache.m:fetchEntryForKey:"]);
}

#[test]
fn the_bridged_swift_to_objc_edge_names_its_framework_and_confidence() {
    let built = Project::new()
        .src("Sources/Caller.swift", "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n}\n")
        .indexed("Sources/Cache.h", CACHE_H)
        .node(hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1))
        .indexed("Sources/Cache.m", CACHE_M)
        .node(objc_method("fetchEntryForKey:", "Sources/Cache.m", 2))
        .build();
    let edge = built.edge("load", "fetchEntryForKey:", EdgeKind::Calls).expect("the bridged edge");
    let meta = edge.metadata.as_ref().expect("edge metadata");
    assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
    assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
}

#[test]
fn an_objc_selector_reaches_the_swift_method_marked_objc_through_the_driver() {
    // The reference's source is the caller's node ID (the grammar's `from_node_id`), not its name.
    let caller = objc_method("drawChart", "Sources/Caller.m", 3);
    let caller_id = caller.id.clone();
    let built = Project::new()
        .src("Sources/Chart.swift", "import UIKit\nclass Chart {\n    @objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n}\n")
        .indexed("Sources/Caller.m", CALLER_M)
        .node(caller)
        .objc_call(&caller_id, "animateWithXAxisDuration:yAxisDuration:", "Sources/Caller.m", 4)
        .build();
    assert_eq!(built.targets("drawChart", EdgeKind::Calls), ["Sources/Chart.swift:Chart::animate"]);
}

#[test]
fn a_bridge_candidate_is_the_one_first_by_file_then_line_whatever_the_index_order() {
    // `play:` (A.m, line 9) and `playWithSong:` (B.m, line 5) both bridge to the Swift base name `play`. Both files are
    // indexed, so both candidates are in the map.
    let ctx = with_nodes(
        &[("Sources/A.m", PLAY_ON_NINE), ("Sources/B.m", PLAY_WITH_SONG_ON_FIVE)],
        vec![
            hand_node(NodeKind::Method, "playWithSong:", "playWithSong:", "Sources/B.m", Language::Objc, 5),
            hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 9),
        ],
    );
    assert_eq!(
        bridge_answer("play", Language::Swift, "Sources/Caller.swift", &ctx),
        Some(("Sources/A.m:play:".into(), 0.6))
    );
}

#[test]
fn the_first_candidate_is_the_same_node_by_id_for_either_index_order() {
    let play_a = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 9);
    let play_b = hand_node(NodeKind::Method, "playWithSong:", "playWithSong:", "Sources/B.m", Language::Objc, 5);
    let files = [("Sources/A.m", PLAY_ON_NINE), ("Sources/B.m", PLAY_WITH_SONG_ON_FIVE)];
    let bridge = bridge();
    let from_b = with_nodes(&files, vec![play_b.clone(), play_a.clone()]);
    let from_a = with_nodes(&files, vec![play_a.clone(), play_b.clone()]);
    assert_eq!(
        bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", &from_b),
        Some((play_a.id.clone(), 0.6))
    );
    assert_eq!(
        bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", &from_a),
        Some((play_a.id.clone(), 0.6))
    );
}

#[test]
fn candidates_on_one_line_of_one_file_keep_the_index_order() {
    let play = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 9);
    let play_with = hand_node(NodeKind::Method, "playWithSong:", "playWithSong:", "Sources/A.m", Language::Objc, 9);
    // Both declarations are written on line 9.
    let files = [(
        "Sources/A.m",
        "@implementation A\n\n\n\n\n\n\n\n- (void)play:(id)s { } - (void)playWithSong:(id)s { }\n@end\n",
    )];
    let bridge = bridge();
    let first_play = with_nodes(&files, vec![play.clone(), play_with.clone()]);
    let first_play_with = with_nodes(&files, vec![play_with.clone(), play.clone()]);
    assert_eq!(
        bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", &first_play),
        Some((play.id.clone(), 0.6))
    );
    assert_eq!(
        bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", &first_play_with),
        Some((play_with.id.clone(), 0.6))
    );
}

#[test]
fn of_two_candidates_in_one_file_the_earlier_line_is_first_whatever_the_index_order() {
    // `playWithSong:` (line 2) and `play:` (line 4) of one file both bridge to `play`; the later one is indexed first.
    let early = hand_node(NodeKind::Method, "playWithSong:", "playWithSong:", "Sources/A.m", Language::Objc, 2);
    let late = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 4);
    let files = [(
        "Sources/A.m",
        "@implementation A\n- (void)playWithSong:(id)s { }\n\n- (void)play:(id)s { }\n@end\n",
    )];
    let bridge = bridge();
    let reversed = with_nodes(&files, vec![late.clone(), early.clone()]);
    let ordered = with_nodes(&files, vec![early.clone(), late]);
    for ctx in [&reversed, &ordered] {
        assert_eq!(
            bridge_target(bridge.as_ref(), "play", Language::Swift, "Sources/Caller.swift", ctx),
            Some((early.id.clone(), 0.6))
        );
    }
}

#[test]
fn one_bridge_answers_each_context_by_its_own_nodes_across_reuse_and_clear_caches() {
    // Two contexts hold the same file names and a `play:` method on different lines, so their node IDs differ.
    let early = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 9);
    let late = hand_node(NodeKind::Method, "play:", "play:", "Sources/A.m", Language::Objc, 2);
    let one = with_nodes(&[("Sources/A.m", PLAY_ON_NINE)], vec![early.clone()]);
    let two = with_nodes(&[("Sources/A.m", PLAY_ON_TWO)], vec![late.clone()]);
    let shared = bridge();
    let ask = |ctx: &MemoryContext| bridge_target(shared.as_ref(), "play", Language::Swift, "Sources/Caller.swift", ctx);
    assert_eq!(ask(&one), Some((early.id.clone(), 0.6)));
    assert_eq!(ask(&two), Some((late.id.clone(), 0.6)));
    assert_eq!(ask(&one), Some((early.id.clone(), 0.6)), "a repeat answers from the same context");
    shared.clear_caches();
    assert_eq!(ask(&two), Some((late.id.clone(), 0.6)), "after clear_caches the other context is not leaked");
    assert_eq!(ask(&one), Some((early.id.clone(), 0.6)), "after clear_caches the first context answers its own node");
}

#[test]
fn a_generic_cocoa_name_is_never_bridged() {
    // The map is built from these indexed files, so the positive companion (`fetchEntryForKey:`) shows it was reached.
    let ctx = with_nodes(
        &[
            ("Sources/View.m", "- (id)initWithFrame:(CGRect)f { return nil; }\n- (NSInteger)countOfItems:(id)x { return 0; }\n"),
            ("Sources/Cache.m", "- (id)fetchEntryForKey:(NSString *)k { return nil; }\n"),
        ],
        vec![
            objc_method("initWithFrame:", "Sources/View.m", 1),
            objc_method("countOfItems:", "Sources/View.m", 2),
            objc_method("fetchEntryForKey:", "Sources/Cache.m", 1),
        ],
    );
    assert_eq!(bridge_answer("init", Language::Swift, "Sources/Caller.swift", &ctx), None);
    assert_eq!(bridge_answer("count", Language::Swift, "Sources/Caller.swift", &ctx), None);
    assert_eq!(
        bridge_answer("fetchEntry", Language::Swift, "Sources/Caller.swift", &ctx),
        Some(("Sources/Cache.m:fetchEntryForKey:".into(), 0.6))
    );
    assert_eq!(
        bridge_answer("initWithFrame", Language::Swift, "Sources/Caller.swift", &ctx),
        Some(("Sources/View.m:initWithFrame:".into(), 0.6)),
        "only the generic base is suppressed; the selector's own keyword is not"
    );
}

#[test]
fn a_bare_objc_method_name_is_not_bridged_to_a_swift_call() {
    let ctx = with_nodes(
        &[("Sources/Play.m", "- (void)play { }\n")],
        vec![objc_method("play", "Sources/Play.m", 1)],
    );
    assert_eq!(bridge_answer("play", Language::Swift, "Sources/Caller.swift", &ctx), None);
}

#[test]
fn a_swift_call_is_not_linked_to_an_unrelated_language_function_of_the_same_name() {
    let built = Project::new()
        .src("Sources/Caller.swift", "func caller() { play() }\n")
        .src("src/lib.rs", "pub fn play() {}\n")
        .build();
    assert!(built.targets("caller", EdgeKind::Calls).is_empty());
}

#[test]
fn an_objc_selector_raw_name_is_tried_before_its_derived_base_name() {
    let ctx = with_nodes(
        &[("Sources/Player.swift", "@objc func playWithSong(_ s: String) {}\n@objc func play(song: String) {}\n")],
        vec![swift_method("playWithSong", "Sources/Player.swift", 1), swift_method("play", "Sources/Player.swift", 2)],
    );
    assert_eq!(
        bridge_answer("playWithSong:", Language::Objc, "Sources/Caller.m", &ctx),
        Some(("Sources/Player.swift:playWithSong".into(), 0.6))
    );
}

#[test]
fn an_objc_selector_falls_back_to_its_derived_base_name_when_the_raw_name_is_not_exposed() {
    let ctx = with_nodes(
        &[("Sources/Player.swift", "func playWithSong(_ s: String) {}\n@objc func play(song: String) {}\n")],
        vec![swift_method("playWithSong", "Sources/Player.swift", 1), swift_method("play", "Sources/Player.swift", 2)],
    );
    assert_eq!(
        bridge_answer("playWithSong:", Language::Objc, "Sources/Caller.m", &ctx),
        Some(("Sources/Player.swift:play".into(), 0.6))
    );
}

#[test]
fn an_objc_attribute_three_lines_above_the_declaration_marks_it_exposed() {
    let ctx = with_nodes(
        &[("Chart.swift", "\n\n\n\n\n@objc\n\n\nfunc animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
        vec![swift_method("animate", "Chart.swift", 9)],
    );
    assert_eq!(
        bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx),
        Some(("Chart.swift:animate".into(), 0.6))
    );
}

#[test]
fn an_objc_attribute_four_lines_above_the_declaration_does_not_mark_it_exposed() {
    let ctx = with_nodes(
        &[("Chart.swift", "\n\n\n\n@objc\n\n\n\nfunc animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
        vec![swift_method("animate", "Chart.swift", 9)],
    );
    assert_eq!(bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx), None);
}

#[test]
fn an_objc_attribute_on_the_declaration_line_marks_it_exposed() {
    let ctx = with_nodes(
        &[("Chart.swift", "\n\n\n\n\n\n\n\n@objc open func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
        vec![swift_method("animate", "Chart.swift", 9)],
    );
    assert_eq!(
        bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx),
        Some(("Chart.swift:animate".into(), 0.6))
    );
}

#[test]
fn nonobjc_opts_out_even_beside_objc() {
    let ctx = with_nodes(
        &[("Chart.swift", "\n\n\n\n\n\n\n\n@nonobjc @objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
        vec![swift_method("animate", "Chart.swift", 9)],
    );
    assert_eq!(bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx), None);
}

#[test]
fn a_swift_function_without_objc_is_not_a_bridge_target() {
    let ctx = with_nodes(
        &[("Chart.swift", "\n\n\n\n\n\n\n\nfunc animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
        vec![swift_method("animate", "Chart.swift", 9)],
    );
    assert_eq!(bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx), None);
}

#[test]
fn an_objc_selector_with_no_swift_candidate_is_no_answer() {
    let ctx = with_nodes(&[], vec![]);
    assert_eq!(bridge_answer("someUnknownThing:", Language::Objc, "Caller.m", &ctx), None);
}

#[test]
fn init_with_name_and_age_reaches_the_exposed_swift_init_and_not_an_unexposed_one() {
    let init = hand_node(NodeKind::Method, "init", "init", "Sources/Person.swift", Language::Swift, 1);
    assert_eq!(
        answer_in(&[("Sources/Person.swift", "@objc init(name: String, age: Int) {}\n")], &[init.clone()], "initWithName:age:", Language::Objc),
        Some((init.id.clone(), 0.6))
    );
    assert_eq!(
        answer_in(&[("Sources/Person.swift", "init(name: String, age: Int) {}\n")], &[init], "initWithName:age:", Language::Objc),
        None
    );
}

#[test]
fn set_name_reaches_an_exposed_method_or_function_but_never_a_property() {
    let property = hand_node(NodeKind::Property, "name", "name", "Sources/Person.swift", Language::Swift, 1);
    assert_eq!(
        answer_in(&[("Sources/Person.swift", "@objc var name: String = \"\"\n")], &[property], "setName:", Language::Objc),
        None
    );
    let function = hand_node(NodeKind::Function, "name", "name", "Sources/Person.swift", Language::Swift, 1);
    assert_eq!(
        answer_in(&[("Sources/Person.swift", "@objc func name() {}\n")], &[function.clone()], "setName:", Language::Objc),
        Some((function.id.clone(), 0.6))
    );
}

#[test]
fn set_name_tries_the_raw_setter_keyword_before_the_property_base_name() {
    let setter = hand_node(NodeKind::Method, "setName", "setName", "Sources/Person.swift", Language::Swift, 1);
    let getter = hand_node(NodeKind::Method, "name", "name", "Sources/Person.swift", Language::Swift, 2);
    assert_eq!(
        answer_in(
            &[("Sources/Person.swift", "@objc func setName(_ n: String) {}\n@objc func name() {}\n")],
            &[setter.clone(), getter],
            "setName:",
            Language::Objc
        ),
        Some((setter.id.clone(), 0.6))
    );
}

#[test]
fn table_view_reaches_its_base_name_for_a_multi_keyword_selector() {
    let table = swift_method("tableView", "Sources/Table.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Table.swift", "@objc func tableView(_ t: UITableView, didSelectRowAt p: IndexPath) {}\n")],
            &[table.clone()],
            "tableView:didSelectRowAtIndexPath:",
            Language::Objc
        ),
        Some((table.id.clone(), 0.6))
    );
}

#[test]
fn play_by_reaches_the_swift_play_with_an_unlabelled_first_parameter() {
    let play = swift_method("play", "Sources/Play.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Play.swift", "@objc func play(_ song: String, by artist: String) {}\n")],
            &[play.clone()],
            "play:by:",
            Language::Objc
        ),
        Some((play.id.clone(), 0.6))
    );
}

#[test]
fn play_with_song_by_reaches_the_swift_play_with_a_labelled_first_parameter() {
    let play = swift_method("play", "Sources/Play.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Play.swift", "@objc func play(song: String, by artist: String) {}\n")],
            &[play.clone()],
            "playWithSong:by:",
            Language::Objc
        ),
        Some((play.id.clone(), 0.6))
    );
}

#[test]
fn object_for_key_and_fetch_entry_for_key_reach_their_preposition_bases() {
    let object = swift_method("object", "Sources/Store.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Store.swift", "@objc func object(forKey key: String) -> Any? { nil }\n")],
            &[object.clone()],
            "objectForKey:",
            Language::Objc
        ),
        Some((object.id.clone(), 0.6))
    );
    let fetch = swift_method("fetchEntry", "Sources/Cache.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Cache.swift", "@objc func fetchEntry(forKey key: String) {}\n")],
            &[fetch.clone()],
            "fetchEntryForKey:",
            Language::Objc
        ),
        Some((fetch.id.clone(), 0.6))
    );
}

#[test]
fn image_named_in_bundle_has_no_image_candidate_but_its_own_base_name_is_reached() {
    let image = swift_method("image", "Sources/Image.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Image.swift", "@objc func image(named n: String, in b: Bundle) {}\n")],
            &[image],
            "imageNamed:inBundle:",
            Language::Objc
        ),
        None
    );
    let image_named = swift_method("imageNamed", "Sources/Image.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Image.swift", "@objc func imageNamed(_ n: String, inBundle b: Bundle) {}\n")],
            &[image_named.clone()],
            "imageNamed:inBundle:",
            Language::Objc
        ),
        Some((image_named.id.clone(), 0.6))
    );
}

#[test]
fn a_selector_without_a_preposition_and_a_bare_empty_or_colon_only_name_follow_the_fork() {
    let play = swift_method("play", "Sources/Play.swift", 1);
    let files = [("Sources/Play.swift", "@objc func play(_ s: String) {}\n")];
    assert_eq!(answer_in(&files, &[play.clone()], "play:", Language::Objc), Some((play.id.clone(), 0.6)));
    assert_eq!(answer_in(&files, &[play.clone()], "play", Language::Objc), None, "a bare name has no colon");
    assert_eq!(answer_in(&files, &[play.clone()], "", Language::Objc), None, "an empty name");
    assert_eq!(answer_in(&files, &[play], ":", Language::Objc), None, "a colon alone has no keyword");
}

#[test]
fn a_receiver_prefix_is_stripped_in_both_directions() {
    let fetch = swift_method("fetchEntry", "Sources/Cache.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Cache.swift", "@objc func fetchEntry(forKey k: String) {}\n")],
            &[fetch.clone()],
            "cache.fetchEntryForKey:",
            Language::Objc
        ),
        Some((fetch.id.clone(), 0.6))
    );
    let objc = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
    assert_eq!(
        answer_in(&[("Sources/Cache.m", CACHE_M)], &[objc.clone()], "cache.fetchEntry", Language::Swift),
        Some((objc.id.clone(), 0.6))
    );
}

#[test]
fn a_custom_objc_name_does_not_retarget_an_unrelated_swift_method() {
    // `custom` is a Swift function six lines down; the `@objc(custom:)` on line 1 is outside its three-line window.
    let play = swift_method("play", "Sources/Custom.swift", 1);
    let custom = hand_node(NodeKind::Function, "custom", "custom", "Sources/Custom.swift", Language::Swift, 6);
    assert_eq!(
        answer_in(
            &[("Sources/Custom.swift", "@objc(custom:) func play(_ x: String) {}\n\n\n\n\nfunc custom(_ x: String) {}\n")],
            &[play, custom],
            "custom:",
            Language::Objc
        ),
        None
    );
}

#[test]
fn a_custom_objc_name_exposes_a_swift_method_of_the_same_base_name() {
    let play = swift_method("play", "Sources/Play.swift", 1);
    assert_eq!(
        answer_in(&[("Sources/Play.swift", "@objc(play:) func play(_ s: String) {}\n")], &[play.clone()], "play:", Language::Objc),
        Some((play.id.clone(), 0.6))
    );
}

#[test]
fn an_unexposed_raw_name_falls_back_to_a_custom_named_base() {
    let raw = swift_method("playWithSong", "Sources/Player.swift", 1);
    let base = swift_method("play", "Sources/Player.swift", 2);
    assert_eq!(
        answer_in(
            &[("Sources/Player.swift", "func playWithSong(_ s: String) {}\n@objc(play:) func play(_ s: String) {}\n")],
            &[raw, base.clone()],
            "playWithSong:",
            Language::Objc
        ),
        Some((base.id.clone(), 0.6))
    );
}

#[test]
fn objc_members_and_objc_prefixed_words_are_not_the_objc_attribute() {
    let in_class = swift_method("animate", "Sources/Chart.swift", 2);
    assert_eq!(
        answer_in(
            &[("Sources/Chart.swift", "@objcMembers class Chart {\n    func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n}\n")],
            &[in_class],
            ANIMATE_SELECTOR,
            Language::Objc
        ),
        None
    );
    let prefixed = swift_method("animate", "Sources/Chart.swift", 1);
    assert_eq!(
        answer_in(
            &[("Sources/Chart.swift", "@objcFoo func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            &[prefixed],
            ANIMATE_SELECTOR,
            Language::Objc
        ),
        None
    );
}

#[test]
fn a_nonobjc_above_the_declaration_vetoes_its_objc_and_a_longer_word_is_no_veto() {
    let animate = swift_method("animate", "Chart.swift", 2);
    assert_eq!(
        answer_in(
            &[("Chart.swift", "@nonobjc\n@objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            &[animate.clone()],
            ANIMATE_SELECTOR,
            Language::Objc
        ),
        None
    );
    assert_eq!(
        answer_in(
            &[("Chart.swift", "@nonobjcFoo\n@objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            &[animate.clone()],
            ANIMATE_SELECTOR,
            Language::Objc
        ),
        Some((animate.id.clone(), 0.6))
    );
}

#[test]
fn a_declaration_whose_source_is_not_read_has_no_exposure() {
    // The first index models an unread file: it holds the node but not `Chart.swift`'s text.
    let animate = swift_method("animate", "Chart.swift", 1);
    assert_eq!(answer_in(&[], &[animate.clone()], ANIMATE_SELECTOR, Language::Objc), None);
    assert_eq!(
        answer_in(
            &[("Chart.swift", "@objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            &[animate.clone()],
            ANIMATE_SELECTOR,
            Language::Objc
        ),
        Some((animate.id.clone(), 0.6))
    );
}

#[test]
fn a_swift_frameworks_refuse_an_objective_c_reference_so_a_namesake_protocol_stays_with_its_header() {
    let ctx = with_nodes(
        &[("Sources/SDDiskCache.h", SD_HEADER)],
        vec![hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 1)],
    );
    let r = reference("fn:cls", "SDDiskCache", ReferenceKind::Edge(EdgeKind::Implements), Language::Objc, "Sources/SDDiskCache.h", 3);
    for name in ["swiftui", "uikit", "vapor"] {
        let swift = FrameworkRegistry::default().get(name).expect("the swift resolver");
        assert!(swift.resolve(&r, &ctx, &RustMemo::default()).is_none(), "{name} answered");
    }
}

#[test]
fn b3_a_modelled_header_selects_its_declaring_protocol_through_the_driver() {
    let protocol = hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 1);
    let caller = hand_node(NodeKind::Class, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 3);
    let extension = hand_node(NodeKind::Class, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 5);
    let copy = hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/include/SDDiskCache.h", Language::Objc, 1);
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/ContentView.swift", SWIFTUI_SOURCE);
    ctx.add_file("Sources/SDDiskCache.h", SD_HEADER);
    ctx.add_file("Sources/include/SDDiskCache.h", SD_HEADER);
    for n in [&protocol, &caller, &extension, &copy] {
        ctx.add_node(n.clone());
    }
    let r = objc_conforms(&caller.id, 3);
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(FrameworkRegistry::default());
    let got = resolver.resolve_one(&r).expect("the declaring protocol");
    assert_eq!(got.target_node_id, protocol.id);
    assert_eq!(got.resolved_by, ResolvedBy::QualifiedName);
    assert_eq!(got.confidence, 0.8);
    assert_eq!(got.original, r);
}

#[test]
fn rit_b3_the_store_driver_selects_the_same_declaring_protocol_and_persists_its_edge() {
    let protocol = hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 1);
    let caller = hand_node(NodeKind::Class, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 3);
    let extension = hand_node(NodeKind::Class, "SDDiskCache", "SDDiskCache", "Sources/SDDiskCache.h", Language::Objc, 5);
    let copy = hand_node(NodeKind::Protocol, "SDDiskCache", "SDDiskCache", "Sources/include/SDDiskCache.h", Language::Objc, 1);
    let stored = store_run_with_refs(
        &[("Sources/ContentView.swift", SWIFTUI_SOURCE)],
        &[
            ("Sources/SDDiskCache.h", SD_HEADER, Language::Objc, vec![protocol.clone(), caller.clone(), extension]),
            ("Sources/include/SDDiskCache.h", SD_HEADER, Language::Objc, vec![copy]),
        ],
        &[objc_conforms(&caller.id, 3)],
    );
    let modelled = |p: &&UnresolvedReference| p.from_node_id == caller.id && p.reference_name == "SDDiskCache";
    assert_eq!(stored.pending_before.iter().filter(modelled).count(), 1, "{:?}", stored.pending_before);
    assert_eq!(stored.pending_after.iter().filter(modelled).count(), 0, "the resolved reference left pending");
    let targets: Vec<&str> = stored
        .edges
        .iter()
        .filter(|e| e.source == caller.id && e.kind == EdgeKind::Implements)
        .map(|e| e.target.as_str())
        .collect();
    assert_eq!(targets, [protocol.id.as_str()], "{:?}", stored.edges);
}

#[test]
fn b4_a_swift_call_bridges_to_the_objc_method_by_exact_ids_and_metadata_through_the_driver() {
    let cache_m = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
    let built = Project::new()
        .src("Sources/Caller.swift", SWIFT_CALLER)
        .indexed("Sources/Cache.h", CACHE_H)
        .node(hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1))
        .indexed("Sources/Cache.m", CACHE_M)
        .node(cache_m.clone())
        .build();
    let load = built.named("load").first().expect("the Swift caller").id.clone();
    let found = built
        .resolved()
        .iter()
        .find(|r| r.target_node_id == cache_m.id)
        .expect("the bridged answer");
    assert_eq!(found.original.from_node_id, load);
    assert_eq!(found.resolved_by, ResolvedBy::Framework);
    assert_eq!(found.confidence, 0.6);
    let edges: Vec<&Edge> = built
        .all_edges()
        .iter()
        .filter(|e| e.source == load && e.target == cache_m.id && e.kind == EdgeKind::Calls)
        .collect();
    assert_eq!(edges.len(), 1, "{:?}", built.all_edges());
    let edge = edges[0];
    let meta = edge.metadata.as_ref().expect("edge metadata");
    assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
    assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
    assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some(found.original.reference_name.as_str()));
    assert!(meta.get("refKind").is_none(), "a Calls reference carries no refKind");
    assert_eq!(edge.line, Some(found.original.line));
    assert_eq!(edge.column, Some(found.original.column));
    assert!(edge.provenance.is_none(), "the driver sets no provenance");
}

#[test]
fn b4_an_objc_selector_bridges_to_the_swift_method_by_exact_ids_and_metadata_through_the_driver() {
    let caller = objc_method("drawChart", "Sources/Caller.m", 3);
    let caller_id = caller.id.clone();
    let built = Project::new()
        .src("Sources/Chart.swift", CHART)
        .indexed("Sources/Caller.m", CALLER_M)
        .node(caller)
        .objc_call(&caller_id, ANIMATE_SELECTOR, "Sources/Caller.m", 4)
        .build();
    let animate = built.named("animate").first().expect("the Swift method").id.clone();
    let expected = reference(&caller_id, ANIMATE_SELECTOR, ReferenceKind::Edge(EdgeKind::Calls), Language::Objc, "Sources/Caller.m", 4);
    let found = built
        .resolved()
        .iter()
        .find(|r| r.target_node_id == animate)
        .expect("the bridged answer");
    assert_eq!(found.original, expected);
    assert_eq!(found.resolved_by, ResolvedBy::Framework);
    assert_eq!(found.confidence, 0.6);
    let edges: Vec<&Edge> = built
        .all_edges()
        .iter()
        .filter(|e| e.source == caller_id && e.target == animate && e.kind == EdgeKind::Calls)
        .collect();
    assert_eq!(edges.len(), 1, "{:?}", built.all_edges());
    let edge = edges[0];
    let meta = edge.metadata.as_ref().expect("edge metadata");
    assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
    assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
    assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some(ANIMATE_SELECTOR));
    assert!(meta.get("refKind").is_none(), "a Calls reference carries no refKind");
    assert_eq!(edge.line, Some(4));
    assert_eq!(edge.column, Some(0));
    assert!(edge.provenance.is_none(), "the driver sets no provenance");
}

#[test]
fn rit_b4_the_store_persists_the_swift_to_objc_bridge_edge_and_reads_it_back_by_exact_ids() {
    let cache_m = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
    let stored = store_run(
        &[("Sources/Caller.swift", SWIFT_CALLER)],
        &[
            ("Sources/Cache.h", CACHE_H, Language::Objc, vec![hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1)]),
            ("Sources/Cache.m", CACHE_M, Language::Objc, vec![cache_m.clone()]),
        ],
    );
    let load = stored.nodes.iter().find(|n| n.name == "load").expect("the Swift caller").id.clone();
    let modelled = |p: &&UnresolvedReference| p.from_node_id == load && p.reference_name.contains("fetchEntry");
    let pending: Vec<_> = stored.pending_before.iter().filter(modelled).collect();
    assert_eq!(pending.len(), 1, "{:?}", stored.pending_before);
    assert_eq!(stored.pending_after.iter().filter(modelled).count(), 0, "the resolved reference left pending");
    let edges: Vec<&Edge> = stored
        .edges
        .iter()
        .filter(|e| e.source == load && e.target == cache_m.id && e.kind == EdgeKind::Calls)
        .collect();
    assert_eq!(edges.len(), 1, "{:?}", stored.edges);
    let edge = edges[0];
    let meta = edge.metadata.as_ref().expect("edge metadata");
    assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
    assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
    assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some(pending[0].reference_name.as_str()));
    assert_eq!(edge.line, Some(pending[0].line));
    assert_eq!(edge.column, Some(pending[0].column));
    assert!(edge.provenance.is_none(), "the store driver sets no provenance");
}

#[test]
fn rit_b4_the_store_persists_the_objc_to_swift_bridge_edge_and_reads_it_back_by_exact_ids() {
    let caller = objc_method("drawChart", "Sources/Caller.m", 3);
    let modelled_call = reference(&caller.id, ANIMATE_SELECTOR, ReferenceKind::Edge(EdgeKind::Calls), Language::Objc, "Sources/Caller.m", 4);
    let stored = store_run_with_refs(
        &[("Sources/Chart.swift", CHART)],
        &[("Sources/Caller.m", CALLER_M, Language::Objc, vec![caller.clone()])],
        std::slice::from_ref(&modelled_call),
    );
    let animate = stored.nodes.iter().find(|n| n.name == "animate").expect("the Swift method").id.clone();
    let modelled = |p: &&UnresolvedReference| p.from_node_id == caller.id && p.reference_name == ANIMATE_SELECTOR;
    assert_eq!(stored.pending_before.iter().filter(modelled).count(), 1, "{:?}", stored.pending_before);
    assert_eq!(stored.pending_after.iter().filter(modelled).count(), 0, "the resolved reference left pending");
    let edges: Vec<&Edge> = stored
        .edges
        .iter()
        .filter(|e| e.source == caller.id && e.target == animate && e.kind == EdgeKind::Calls)
        .collect();
    assert_eq!(edges.len(), 1, "{:?}", stored.edges);
    let edge = edges[0];
    let meta = edge.metadata.as_ref().expect("edge metadata");
    assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
    assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
    assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some(ANIMATE_SELECTOR));
    assert_eq!(edge.line, Some(4));
    assert_eq!(edge.column, Some(0));
    assert!(edge.provenance.is_none(), "the store driver sets no provenance");
}

#[test]
fn rit_b4_beside_a_bridged_call_a_store_call_to_an_unrelated_rust_function_stays_unbridged() {
    let cache_m = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
    let stored = store_run(
        &[
            ("Sources/Caller.swift", "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n    play()\n}\n"),
            ("src/lib.rs", "pub fn play() {}\n"),
        ],
        &[
            ("Sources/Cache.h", CACHE_H, Language::Objc, vec![hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1)]),
            ("Sources/Cache.m", CACHE_M, Language::Objc, vec![cache_m.clone()]),
        ],
    );
    let load = stored.nodes.iter().find(|n| n.name == "load").expect("the Swift caller").id.clone();
    let targets: Vec<&str> = stored
        .edges
        .iter()
        .filter(|e| e.source == load && e.kind == EdgeKind::Calls)
        .map(|e| e.target.as_str())
        .collect();
    assert_eq!(targets, [cache_m.id.as_str()], "{:?}", stored.edges);
}

#[test]
fn rit_a_store_written_swift_to_objc_edge_keeps_its_framework_and_confidence() {
    let cache_m = objc_method("fetchEntryForKey:", "Sources/Cache.m", 2);
    let target = cache_m.id.clone();
    let edges: Vec<Edge> = store_edges(
        &[("Sources/Caller.swift", "import Foundation\n\nfunc load(cache: Cache) {\n    _ = cache.fetchEntry(forKey: \"x\")\n}\n")],
        &[
            ("Sources/Cache.h", "@interface Cache : NSObject\n@end\n", Language::Objc, vec![hand_node(NodeKind::Class, "Cache", "Cache", "Sources/Cache.h", Language::Objc, 1)]),
            ("Sources/Cache.m", "@implementation Cache\n- (id)fetchEntryForKey:(NSString *)key { return nil; }\n@end\n", Language::Objc, vec![cache_m]),
        ],
    );
    let bridged: Vec<&Edge> = edges
        .iter()
        .filter(|e| e.target == target && e.kind == EdgeKind::Calls)
        .collect();
    assert_eq!(bridged.len(), 1, "{edges:?}");
    let meta = bridged[0].metadata.as_ref().expect("edge metadata");
    assert_eq!(meta.get("framework").and_then(|v| v.as_str()), Some("swift-objc-bridge"));
    assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.6));
}

#[test]
fn rit_a_store_written_swift_call_to_an_unrelated_rust_function_makes_no_call_edge() {
    // `play` exists only in Rust: the ordinary name match may not cross into another code family, and the bridge
    // answers only Objective-C selectors and their Swift bases.
    let edges = store_edges(
        &[
            ("Sources/Caller.swift", "func caller() { play() }\n"),
            ("src/lib.rs", "pub fn play() {}\n"),
        ],
        &[],
    );
    assert!(edges.iter().all(|e| e.kind != EdgeKind::Calls), "{edges:?}");
}
