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

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_driver::ReferenceResolver;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_scope_data::RustMemo;
use ::resolve_base_model::types::ResolvedBy;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;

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

pub(crate) mod detection;
pub(crate) mod candidates;
pub(crate) mod exposure;
pub(crate) mod selectors;
pub(crate) mod attributes;
pub(crate) mod protocols;
pub(crate) mod driver;
pub(crate) mod persistence;
