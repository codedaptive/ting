// codechi:test rit
//! The framework registry and the driver's contract for framework answers (fork `src/resolution/frameworks/index.ts`
//! and the framework pass of `src/resolution/index.ts`). The driver tests use `Fake` frameworks so each contract is read
//! alone; the default registry contains Express, Svelte, SvelteKit navigation, Vue Router, Astro, Spring, Go, Rust, SwiftUI, UIKit, Vapor, the Swift–Objective-C bridge, CICS and Terraform, in fork order.
//! Svelte's answers are tested by the unit tests in `crates/resolve/src/frameworks/svelte`, the others' in their
//! framework tests. The default registry's order and `register`'s append and replace contracts are unit tests in
//! `crates/resolve/src/frameworks/framework_registry_*_tests.rs`.
//!
//! Package-dependency discovery and post-extraction/cross-file processing are outside these tests. The registry API
//! exercised here is registration, lookup, enumeration and detection, with extraction/resolution on `FrameworkResolver`.
//!
//! The fork's two Markdown import guards are omitted: the pinned fork never produces Markdown-language nodes,
//! so the guards cannot fire and their omission changes no answer. The code-family gate remains active; any future
//! Markdown language support must include its guards.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use ::extract::extract_file;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::driver::ImportStrategy;
use ::resolve::driver::ReferenceResolver;
use ::resolve::driver::go::GoMemo;
use ::resolve::frameworks::applicable_frameworks;
use ::resolve::frameworks::extract_frameworks;
use ::resolve::frameworks::resolving_frameworks;
use ::resolve::frameworks::FrameworkRegistry;
use ::resolve::frameworks::FrameworkResolver;
use ::resolve::name_match::match_by_qualified_name;
use ::resolve::name_match::match_reference;
use ::resolve::name_match::ExactNameMemo;
use ::resolve::rust::RustMemo;
use ::resolve::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

use crate::frameworks_support::{hand_node, persist, reference, Fake, Log, Project};

fn names_of(list: &[Arc<dyn FrameworkResolver>]) -> Vec<String> {
    list.iter().map(|f| f.name().to_string()).collect()
}

fn list(items: Vec<Fake>) -> Vec<Arc<dyn FrameworkResolver>> {
    items
        .into_iter()
        .map(|f| Arc::new(f) as Arc<dyn FrameworkResolver>)
        .collect()
}

fn swift_call(name: &str) -> ::resolve_base::types::UnresolvedRef {
    reference(
        "fn:App/Caller.swift:caller:1",
        name,
        ReferenceKind::Edge(EdgeKind::Calls),
        Language::Swift,
        "App/Caller.swift",
        2,
    )
}

/// A Swift function `zz_target` in `App/Target.swift`, and the context holding it.
fn target_ctx() -> (MemoryContext, Node) {
    let target = hand_node(
        NodeKind::Function,
        "zz_target",
        "zz_target",
        "App/Target.swift",
        Language::Swift,
        1,
    );
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Target.swift", "func zz_target() {}\n");
    ctx.add_node(target.clone());
    (ctx, target)
}

#[test]
fn rit_get_returns_the_named_resolver_or_nothing() {
    let registry = FrameworkRegistry::default();
    assert_eq!(
        registry.get("vapor").map(|f| f.name().to_string()),
        Some("vapor".into())
    );
    assert!(registry.get("react").is_none());
}

#[test]
fn rit_detect_keeps_the_frameworks_that_detect_in_registry_order() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("first-yes")));
    registry.register(Arc::new(Fake::new("middle-no").detects(Ok(false))));
    registry.register(Arc::new(Fake::new("last-yes")));
    let found = registry.detect(&MemoryContext::default());
    assert_eq!(names_of(&found), ["first-yes", "last-yes"]);
}

#[test]
fn rit_a_detect_error_leaves_only_that_framework_out() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("broken").detects(Err("no manifest".into()))));
    registry.register(Arc::new(Fake::new("fine")));
    let found = registry.detect(&MemoryContext::default());
    assert_eq!(names_of(&found), ["fine"]);
}

#[test]
fn rit_detection_reads_the_context_it_is_given() {
    let mut swift_project = MemoryContext::default();
    swift_project.add_file("App/Home.swift", "import SwiftUI\n");
    let registry = FrameworkRegistry::default();
    assert!(names_of(&registry.detect(&swift_project)).contains(&"swiftui".to_string()));
    assert!(!names_of(&registry.detect(&MemoryContext::default())).contains(&"swiftui".to_string()));
}

#[test]
fn rit_applicable_keeps_a_framework_that_lists_no_language_but_not_one_that_lists_none() {
    let found = applicable_frameworks(
        &list(vec![Fake::new("universal"), Fake::new("empty").languages(&[])]),
        Language::Swift,
    );
    assert_eq!(names_of(&found), ["universal"]);
}

#[test]
fn rit_resolving_reads_resolve_languages_before_languages() {
    let items = || {
        list(vec![Fake::new("split")
            .languages(&[Language::Swift])
            .resolve_languages(&[Language::Rust])])
    };
    assert!(resolving_frameworks(&items(), Language::Swift).is_empty());
    assert_eq!(names_of(&resolving_frameworks(&items(), Language::Rust)), ["split"]);
}

#[test]
fn rit_resolving_falls_back_to_languages_when_resolve_languages_is_absent() {
    let items = list(vec![Fake::new("plain").languages(&[Language::Swift])]);
    assert_eq!(names_of(&resolving_frameworks(&items, Language::Swift)), ["plain"]);
    assert!(resolving_frameworks(&items, Language::Rust).is_empty());
}

#[test]
fn rit_extraction_runs_only_for_languages_listed_in_languages() {
    let decoy = hand_node(NodeKind::Route, "GET /x", "x", "App/A.swift", Language::Swift, 1);
    let items = list(vec![Fake::new("split")
        .languages(&[Language::Rust])
        .resolve_languages(&[Language::Swift])
        .extracts(decoy)]);
    let found = extract_frameworks("App/A.swift", "", Language::Swift, &items);
    assert!(found.nodes.is_empty());
}

#[test]
fn rit_extraction_concatenates_the_applicable_frameworks_in_detected_order() {
    let items = list(vec![
        Fake::new("first").languages(&[Language::Swift]).extracts(hand_node(
            NodeKind::Route,
            "first-node",
            "a",
            "App/A.swift",
            Language::Swift,
            1,
        )),
        Fake::new("second").languages(&[Language::Swift]).extracts(hand_node(
            NodeKind::Route,
            "second-node",
            "b",
            "App/A.swift",
            Language::Swift,
            2,
        )),
    ]);
    let found = extract_frameworks("App/A.swift", "", Language::Swift, &items);
    let names: Vec<&str> = found.nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["first-node", "second-node"]);
}

#[test]
fn rit_a_framework_with_no_extraction_adds_no_nodes_or_references() {
    let items = list(vec![Fake::new("silent").languages(&[Language::Swift])]);
    let found = extract_frameworks("App/A.swift", "", Language::Swift, &items);
    assert!(found.nodes.is_empty());
    assert!(found.references.is_empty());
}

#[test]
fn rit_initialize_clears_the_framework_caches_before_it_detects() {
    let log: Log = Arc::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("cached").logged(log.clone())));
    let ctx = MemoryContext::default();
    let mut resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    log.lock().expect("the log").clear();
    resolver.initialize();
    assert_eq!(*log.lock().expect("the log"), ["clear", "detect"]);
}

#[test]
fn rit_clear_caches_keeps_the_detection_and_the_answers() {
    let (ctx, target) = target_ctx();
    let log: Log = Arc::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("kept")
            .languages(&[Language::Swift])
            .claims("zz_kept")
            .answers("zz_kept", &target.id, 0.8)
            .logged(log.clone()),
    ));
    let mut resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    log.lock().expect("the log").clear();
    resolver.clear_caches();
    assert!(!log.lock().expect("the log").iter().any(|e| e == "detect"));
    assert!(resolver.resolve_one(&swift_call("zz_kept")).is_some());
}

#[test]
fn rit_initialize_detects_again_for_the_languages_already_asked() {
    let (ctx, target) = target_ctx();
    let flag = Arc::new(AtomicBool::new(false));
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("late")
            .languages(&[Language::Swift])
            .claims("zz_late")
            .answers("zz_late", &target.id, 0.8)
            .detects_when(flag.clone()),
    ));
    let mut resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    let call = swift_call("zz_late");
    assert!(resolver.resolve_one(&call).is_none());
    flag.store(true, Ordering::SeqCst);
    resolver.initialize();
    assert!(resolver.resolve_one(&call).is_some());
}

#[test]
fn rit_a_first_framework_at_or_above_point_nine_answers_at_once() {
    // The fork's 0.9 cutoff treats a high-confidence framework answer as sufficient to stop searching. The log shows
    // that the later framework, which would answer higher (0.95), is never asked.
    let (_, target) = target_ctx();
    let first_log: Log = Default::default();
    let higher_log: Log = Default::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("first")
            .languages(&[Language::Swift])
            .claims("zz_pick")
            .answers("zz_pick", &target.id, 0.9)
            .logged(first_log.clone()),
    ));
    registry.register(Arc::new(
        Fake::new("higher")
            .languages(&[Language::Swift])
            .claims("zz_pick")
            .answers("zz_pick", &target.id, 0.95)
            .logged(higher_log.clone()),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_pick() }\n")
        .node(target)
        .build_with(registry);
    let answer = built
        .resolved()
        .iter()
        .find(|r| r.original.reference_name == "zz_pick")
        .expect("an answer");
    assert_eq!(answer.resolved_by, ResolvedBy::Framework);
    assert_eq!(answer.confidence, 0.9);
    assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("first"));
    let asked_first = first_log.lock().expect("the first log").clone();
    let asked_higher = higher_log.lock().expect("the higher log").clone();
    assert!(asked_first.iter().any(|c| c == "resolve:zz_pick"), "{asked_first:?}");
    assert!(
        asked_higher.iter().all(|c| !c.starts_with("resolve:")),
        "the later framework was asked to resolve: {asked_higher:?}"
    );
}

#[test]
fn rit_lower_candidates_keep_the_discovery_order_on_a_tie() {
    let (_, target) = target_ctx();
    let mut registry = FrameworkRegistry::default();
    for name in ["low-a", "low-b"] {
        registry.register(Arc::new(
            Fake::new(name)
                .languages(&[Language::Swift])
                .claims("zz_tie")
                .answers("zz_tie", &target.id, 0.7),
        ));
    }
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_tie() }\n")
        .node(target)
        .build_with(registry);
    let answer = built.resolved().iter().find(|r| r.original.reference_name == "zz_tie").expect("an answer");
    assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("low-a"));
}

#[test]
fn rit_a_strictly_higher_lower_candidate_replaces_the_earlier_one() {
    let (_, target) = target_ctx();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("low-a")
            .languages(&[Language::Swift])
            .claims("zz_tie")
            .answers("zz_tie", &target.id, 0.7),
    ));
    registry.register(Arc::new(
        Fake::new("low-b")
            .languages(&[Language::Swift])
            .claims("zz_tie")
            .answers("zz_tie", &target.id, 0.75),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_tie() }\n")
        .node(target)
        .build_with(registry);
    let answer = built.resolved().iter().find(|r| r.original.reference_name == "zz_tie").expect("an answer");
    assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("low-b"));
    assert_eq!(answer.confidence, 0.75);
}

#[test]
fn rit_an_import_answer_at_point_nine_is_not_displaced_by_a_lower_framework() {
    let mut registry = FrameworkRegistry::default();
    let decoy = hand_node(NodeKind::Function, "zz_imp", "zz_imp", "App/Decoy.ts", Language::Typescript, 1);
    registry.register(Arc::new(
        Fake::new("typed")
            .languages(&[Language::Typescript])
            .claims("zz_imp")
            .answers("zz_imp", &decoy.id, 0.6),
    ));
    let built = Project::new()
        .src("lib/a.ts", "export function zz_imp() {}\n")
        .src("app/b.ts", "import { zz_imp } from '../lib/a';\nfunction use() { zz_imp(); }\n")
        .node(decoy)
        .with_imports()
        .build_with(registry);
    assert_eq!(
        built.targets("use", EdgeKind::Calls),
        ["lib/a.ts:zz_imp"]
    );
}

#[test]
fn rit_a_framework_that_owns_a_reference_stops_the_ordinary_match_even_when_it_finds_nothing() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("owner").languages(&[Language::Swift]).claims("zz_owned").owns()));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_owned() }\n")
        .src("App/Other.swift", "func zz_owned() {}\n")
        .build_with(registry);
    assert!(built.targets("caller", EdgeKind::Calls).is_empty());
}

#[test]
fn rit_an_owning_framework_answers_with_the_best_of_the_candidates() {
    let (_, target) = target_ctx();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("owner")
            .languages(&[Language::Swift])
            .claims("zz_both")
            .owns()
            .answers("zz_both", &target.id, 0.6),
    ));
    registry.register(Arc::new(
        Fake::new("better")
            .languages(&[Language::Swift])
            .claims("zz_both")
            .answers("zz_both", &target.id, 0.7),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_both() }\n")
        .node(target)
        .build_with(registry);
    let answer = built.resolved().iter().find(|r| r.original.reference_name == "zz_both").expect("an answer");
    assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("better"));
    assert_eq!(answer.confidence, 0.7);
}

#[test]
fn rit_a_claimed_name_the_index_lacks_reaches_the_framework_for_its_language() {
    let (_, target) = target_ctx();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("swift-only")
            .languages(&[Language::Swift])
            .claims("zz_claimed")
            .answers("zz_claimed", &target.id, 0.8),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_claimed() }\n")
        .node(target)
        .build_with(registry);
    assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Target.swift:zz_target"]);
}

#[test]
fn rit_a_claim_does_not_admit_the_name_for_another_language() {
    let (_, target) = target_ctx();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("swift-only")
            .languages(&[Language::Swift])
            .claims("zz_claimed")
            .answers("zz_claimed", &target.id, 0.8),
    ));
    let built = Project::new()
        .src("src/main.rs", "fn caller() { zz_claimed(); }\n")
        .node(target)
        .build_with(registry);
    assert!(built.resolved().is_empty());
}

#[test]
fn rit_a_function_value_reference_is_never_answered_by_a_framework() {
    // Fork index.ts 1765–1789: a `function_ref` returns from its own branch (import, then `matchFunctionRef`) and "never
    // reach[es] the framework or fuzzy strategies". The fake would answer with the decoy at 0.95 if it were asked.
    let decoy = hand_node(NodeKind::Function, "zz_fn_decoy", "zz_fn_decoy", "App/Decoy.swift", Language::Swift, 1);
    let real = hand_node(NodeKind::Function, "zz_fn", "zz_fn", "App/Real.swift", Language::Swift, 1);
    let real_id = real.id.clone();
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Real.swift", "func zz_fn() {}\n");
    ctx.add_node(real);
    ctx.add_node(decoy.clone());
    let log: Log = Default::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("claimer")
            .languages(&[Language::Swift])
            .claims("zz_fn")
            .answers("zz_fn", &decoy.id, 0.95)
            .logged(log.clone()),
    ));
    let value = reference(
        "fn:App/Caller.swift:caller:1",
        "zz_fn",
        ReferenceKind::FunctionRef,
        Language::Swift,
        "App/Caller.swift",
        1,
    );
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    let answer = resolver.resolve_one(&value).map(|r| r.target_node_id);
    assert_eq!(answer, Some(real_id));
    let asked = log.lock().expect("the log").clone();
    assert!(asked.iter().all(|c| !c.starts_with("resolve:")), "the framework was asked: {asked:?}");
}

#[test]
fn rit_a_framework_call_answer_may_cross_into_another_code_family() {
    let rust_target = hand_node(NodeKind::Function, "zz_rust", "zz_rust", "src/lib.rs", Language::Rust, 1);
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("bridge-like")
            .languages(&[Language::Swift])
            .claims("zz_into_rust")
            .answers("zz_into_rust", &rust_target.id, 0.8),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_into_rust() }\n")
        .node(rust_target)
        .build_with(registry);
    assert_eq!(built.targets("caller", EdgeKind::Calls), ["src/lib.rs:zz_rust"]);
}

#[test]
fn rit_a_framework_reference_answer_may_not_cross_into_another_code_family() {
    let rust_target = hand_node(NodeKind::Function, "zz_rust", "zz_rust", "src/lib.rs", Language::Rust, 1);
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("bridge-like")
            .languages(&[Language::Swift])
            .claims("zz_ref_rust")
            .answers("zz_ref_rust", &rust_target.id, 0.8),
    ));
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Caller.swift", "let v = zz_ref_rust\n");
    ctx.add_node(rust_target);
    let reference_ref = reference(
        "fn:App/Caller.swift:caller:1",
        "zz_ref_rust",
        ReferenceKind::Edge(EdgeKind::References),
        Language::Swift,
        "App/Caller.swift",
        1,
    );
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    assert!(resolver.resolve_one(&reference_ref).is_none());
}

#[test]
fn rit_a_framework_answer_names_its_framework_on_the_edge() {
    let (_, target) = target_ctx();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("named")
            .languages(&[Language::Swift])
            .claims("zz_named")
            .answers("zz_named", &target.id, 0.8),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_named() }\n")
        .node(target)
        .build_with(registry);
    let edge = built.edge("caller", "zz_target", EdgeKind::Calls).expect("the framework edge");
    assert_eq!(edge.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("named"));
    assert_eq!(edge.metadata.as_ref().and_then(|m| m.get("resolvedBy")).and_then(|v| v.as_str()), Some("framework"));
}

#[test]
fn rit_a_framework_candidate_wins_an_equal_confidence_tie_with_the_ordinary_name_match() {
    // Framework candidates precede the name match, and higher_confidence keeps the first on equal scores.
    // Two ordinary copies of `zz_tie`, one beside the caller and one in another directory, make the nearby copy
    // uniquely closest, which match_by_exact_name scores at 0.8. The framework-free control reads that score.
    let decoy = hand_node(NodeKind::Function, "zz_tie_decoy", "zz_tie_decoy", "App/Decoy.swift", Language::Swift, 1);
    let decoy_id = decoy.id.clone();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("tied")
            .languages(&[Language::Swift])
            .claims("zz_tie")
            .answers("zz_tie", &decoy_id, 0.8),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_tie() }\n")
        .src("App/Target.swift", "func zz_tie() {}\n")
        .src("Other/Target.swift", "func zz_tie() {}\n")
        .node(decoy)
        .build_with(registry);
    let answer = built.resolved().iter().find(|r| r.original.reference_name == "zz_tie").expect("an answer");
    assert_eq!(answer.target_node_id, decoy_id);
    assert_eq!(answer.confidence, 0.8);
    assert_eq!(answer.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()), Some("tied"));
    let ordinary = Project::new()
        .src("App/Caller.swift", "func caller() { zz_tie() }\n")
        .src("App/Target.swift", "func zz_tie() {}\n")
        .src("Other/Target.swift", "func zz_tie() {}\n")
        .build();
    let beside_caller = ordinary
        .named("zz_tie")
        .into_iter()
        .find(|n| n.file_path == "App/Target.swift")
        .expect("the copy beside the caller")
        .id
        .clone();
    let found = ordinary.resolved().iter().find(|r| r.original.reference_name == "zz_tie").expect("an ordinary answer");
    assert_eq!(found.target_node_id, beside_caller);
    assert_eq!(found.resolved_by, ResolvedBy::ExactMatch);
    assert_eq!(found.confidence, 0.8);
}

#[test]
fn rit_a_higher_ordinary_name_match_beats_a_lower_framework_candidate() {
    // The singleton name match (0.9, match_by_exact_name.rs 146–159) against a framework answer at 0.75: the strictly
    // higher candidate wins.
    let decoy = hand_node(NodeKind::Function, "zz_low_decoy", "zz_low_decoy", "App/Decoy.swift", Language::Swift, 1);
    let decoy_id = decoy.id.clone();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("lower")
            .languages(&[Language::Swift])
            .claims("zz_low")
            .answers("zz_low", &decoy_id, 0.75),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_low() }\n")
        .src("App/Target.swift", "func zz_low() {}\n")
        .node(decoy)
        .build_with(registry);
    assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Target.swift:zz_low"]);
}

#[test]
fn rit_a_framework_candidate_above_the_ordinary_name_match_wins() {
    // The ordinary name match is the closest copy of `zz_high`, at 0.8 (the tie test above), so the framework's 0.85 is
    // strictly higher. The control asks the same project with no framework, so the 0.8 is read.
    let decoy = hand_node(NodeKind::Function, "zz_high_decoy", "zz_high_decoy", "App/Decoy.swift", Language::Swift, 1);
    let decoy_id = decoy.id.clone();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("higher")
            .languages(&[Language::Swift])
            .claims("zz_high")
            .answers("zz_high", &decoy_id, 0.85),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_high() }\n")
        .src("App/Target.swift", "func zz_high() {}\n")
        .src("Other/Target.swift", "func zz_high() {}\n")
        .node(decoy)
        .build_with(registry);
    assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Decoy.swift:zz_high_decoy"]);
    let ordinary = Project::new()
        .src("App/Caller.swift", "func caller() { zz_high() }\n")
        .src("App/Target.swift", "func zz_high() {}\n")
        .src("Other/Target.swift", "func zz_high() {}\n")
        .build();
    let beside_caller = ordinary
        .named("zz_high")
        .into_iter()
        .find(|n| n.file_path == "App/Target.swift")
        .expect("the copy beside the caller")
        .id
        .clone();
    let found = ordinary.resolved().iter().find(|r| r.original.reference_name == "zz_high").expect("an ordinary answer");
    assert_eq!(found.target_node_id, beside_caller);
    assert_eq!(found.resolved_by, ResolvedBy::ExactMatch);
    assert_eq!(found.confidence, 0.8);
}

#[test]
fn rit_an_explicitly_empty_resolve_languages_list_answers_no_language_even_when_languages_names_one() {
    // index.ts `frameworksByLanguage` uses `resolveLanguages` when it is given, else `languages`: an empty override is
    // given, so the framework resolves nothing.
    // The claimed spelling `zz_claimed_only` names no node, so only the framework could answer it: the empty override
    // leaves no edge, and the same fake without the override answers it (the positive control, against vacuity).
    let (_, target) = target_ctx();
    let answering = |resolve_languages: Option<&[Language]>| {
        let log: Log = Default::default();
        let mut fake = Fake::new("none")
            .languages(&[Language::Swift])
            .claims("zz_claimed_only")
            .answers("zz_claimed_only", &target.id, 0.8)
            .logged(log.clone());
        if let Some(list) = resolve_languages {
            fake = fake.resolve_languages(list);
        }
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(fake));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_claimed_only() }\n")
            .node(target.clone())
            .build_with(registry);
        (built, log)
    };
    let none: &[Language] = &[];
    let (empty, empty_log) = answering(Some(none));
    assert!(empty.targets("caller", EdgeKind::Calls).is_empty());
    let asked = empty_log.lock().expect("the log").clone();
    assert!(asked.iter().all(|c| !c.starts_with("resolve:")), "{asked:?}");
    let (positive, positive_log) = answering(None);
    assert_eq!(
        positive.targets("caller", EdgeKind::Calls),
        ["App/Target.swift:zz_target"]
    );
    let asked = positive_log.lock().expect("the log").clone();
    assert!(asked.iter().any(|c| c == "resolve:zz_claimed_only"), "{asked:?}");
}

#[test]
fn rit_a_fake_framework_answer_persists_with_its_kind_and_metadata_through_a_store_batch() {
    // Custom-fake composition, labelled as such: the fake resolves in memory through the driver (`Project`), then
    // `persist` writes the nodes and the edges `create_edges` made with `StoreBatch` and reads them back.
    // The separate store-backed test composition (`store_run`) uses the default registry and cannot carry a fake.
    let (_, target) = target_ctx();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("first")
            .languages(&[Language::Swift])
            .claims("zz_store")
            .answers("zz_store", &target.id, 0.8),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_store() }\n")
        .node(target)
        .build_with(registry);
    let made = built.edge("caller", "zz_target", EdgeKind::Calls).expect("the in-memory call").clone();
    let persisted = persist(&built);
    let stored = persisted
        .iter()
        .find(|e| e.source == made.source && e.target == made.target && e.kind == EdgeKind::Calls)
        .expect("the persisted call");
    assert_eq!(stored.metadata, made.metadata);
    assert_eq!(
        stored.metadata.as_ref().and_then(|m| m.get("framework")).and_then(|v| v.as_str()),
        Some("first")
    );
}

#[test]
fn rit_part_a_resolve_languages_override_answers_a_reference_in_a_language_it_lists() {
    // Fork index.ts 1729–1737: `frameworksByLanguage` reads `resolveLanguages` when it is given, else `languages`.
    let decoy = hand_node(NodeKind::Function, "zz_ov_decoy", "zz_ov_decoy", "App/Decoy.swift", Language::Swift, 1);
    let log: Log = Default::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("override")
            .languages(&[Language::Typescript])
            .resolve_languages(&[Language::Swift])
            .claims("zz_ov")
            .answers("zz_ov", &decoy.id, 0.8)
            .logged(log.clone()),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_ov() }\n")
        .node(decoy)
        .build_with(registry);
    assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Decoy.swift:zz_ov_decoy"]);
    let asked = log.lock().expect("the log").clone();
    assert!(asked.iter().any(|c| c == "resolve:zz_ov"), "{asked:?}");
}

#[test]
fn rit_part_a_resolve_languages_override_does_not_ask_the_framework_for_an_unlisted_language() {
    let decoy = hand_node(NodeKind::Function, "zz_ov_decoy", "zz_ov_decoy", "App/Decoy.swift", Language::Swift, 1);
    let log: Log = Default::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("override")
            .languages(&[Language::Typescript])
            .resolve_languages(&[Language::Swift])
            .claims("zz_ov")
            .answers("zz_ov", &decoy.id, 0.8)
            .logged(log.clone()),
    ));
    let built = Project::new()
        .src("App/Caller.ts", "function caller() { zz_ov(); }\n")
        .node(decoy)
        .build_with(registry);
    assert!(built.targets("caller", EdgeKind::Calls).is_empty());
    let asked = log.lock().expect("the log").clone();
    assert!(asked.iter().all(|c| !c.starts_with("resolve:")), "{asked:?}");
}

#[test]
fn rit_part_a_a_framework_that_lists_no_language_answers_a_reference_in_any_language() {
    let decoy = hand_node(NodeKind::Function, "zz_uni_decoy", "zz_uni_decoy", "App/Decoy.ts", Language::Typescript, 1);
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("universal").claims("zz_uni").answers("zz_uni", &decoy.id, 0.8),
    ));
    let built = Project::new()
        .src("App/Caller.ts", "function caller() { zz_uni(); }\n")
        .node(decoy)
        .build_with(registry);
    assert_eq!(built.targets("caller", EdgeKind::Calls), ["App/Decoy.ts:zz_uni_decoy"]);
}

#[test]
fn rit_part_a_framework_extraction_references_keep_their_order_across_frameworks_and_their_identity() {
    let r1 = reference("fn:App/A.swift:one:1", "first", ReferenceKind::Edge(EdgeKind::Calls), Language::Swift, "App/A.swift", 3);
    let r2 = reference("fn:App/A.swift:one:1", "second", ReferenceKind::FunctionRef, Language::Swift, "App/A.swift", 4);
    let r3 = reference("fn:App/A.swift:two:9", "third", ReferenceKind::Edge(EdgeKind::Imports), Language::Swift, "App/A.swift", 9);
    let items = list(vec![
        Fake::new("one").languages(&[Language::Swift]).extracts_reference(r1.clone()).extracts_reference(r2.clone()),
        Fake::new("two").languages(&[Language::Swift]).extracts_reference(r3.clone()),
    ]);
    let found = extract_frameworks("App/A.swift", "", Language::Swift, &items);
    assert_eq!(found.references, vec![r1, r2, r3]);
}

#[test]
fn rit_part_a_a_framework_answer_to_an_import_stays_in_its_family_while_a_call_may_cross() {
    // Fork gateFrameworkLanguage (index.ts 4521–4528): a call's framework answer is the bridge exception; a non-call
    // reference's answer must stay in its own code family. The same-family import is the control.
    let rust = hand_node(NodeKind::Function, "zz_fam_rust", "zz_fam_rust", "src/lib.rs", Language::Rust, 1);
    let swift = hand_node(NodeKind::Function, "zz_fam_swift", "zz_fam_swift", "App/Lib.swift", Language::Swift, 1);
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/lib.rs", "pub fn zz_fam_rust() {}\n");
    ctx.add_file("App/Lib.swift", "func zz_fam_swift() {}\n");
    ctx.add_file("App/Caller.swift", "import Lib\n");
    ctx.add_node(rust.clone());
    ctx.add_node(swift.clone());
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("bridge-like")
            .languages(&[Language::Swift])
            .claims("zz_fam_rust")
            .claims("zz_fam_swift")
            .answers("zz_fam_rust", &rust.id, 0.8)
            .answers("zz_fam_swift", &swift.id, 0.8),
    ));
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
    let from = "fn:App/Caller.swift:caller:1";
    let import = |name: &str| reference(from, name, ReferenceKind::Edge(EdgeKind::Imports), Language::Swift, "App/Caller.swift", 1);
    let call = |name: &str| reference(from, name, ReferenceKind::Edge(EdgeKind::Calls), Language::Swift, "App/Caller.swift", 2);
    assert!(resolver.resolve_one(&import("zz_fam_rust")).is_none(), "a cross-family import was answered");
    assert_eq!(
        resolver.resolve_one(&import("zz_fam_swift")).map(|a| a.target_node_id),
        Some(swift.id.clone())
    );
    assert_eq!(
        resolver.resolve_one(&call("zz_fam_rust")).map(|a| a.target_node_id),
        Some(rust.id.clone())
    );
}

/// A test-local import strategy: every reference resolves through the import to `target` at `confidence`.
struct FixedImport {
    target: String,
    confidence: f64,
}

impl ImportStrategy for FixedImport {
    fn resolve_via_import(&self, r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(r, &self.target, self.confidence, ResolvedBy::Import))
    }

    fn admits(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        true
    }
}

/// The two targets `zz_pair` may resolve to: the framework's and the import's.
fn pair_targets() -> (Node, Node) {
    (
        hand_node(NodeKind::Function, "zz_pair_fw", "zz_pair_fw", "App/Frame.swift", Language::Swift, 1),
        hand_node(NodeKind::Function, "zz_pair_imp", "zz_pair_imp", "App/Imported.swift", Language::Swift, 1),
    )
}

/// The target a Swift call to `zz_pair` resolves to, when the framework answers at `fw` and the import at `imp`. No
/// ordinary node carries the name `zz_pair`, so only the two candidates can answer.
fn pair_answer(fw: f64, imp: f64) -> Option<String> {
    let (frame, imported) = pair_targets();
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/Caller.swift", "func caller() { zz_pair() }\n");
    ctx.add_file("App/Frame.swift", "func zz_pair_fw() {}\n");
    ctx.add_file("App/Imported.swift", "func zz_pair_imp() {}\n");
    ctx.add_node(frame.clone());
    ctx.add_node(imported.clone());
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("frame")
            .languages(&[Language::Swift])
            .claims("zz_pair")
            .answers("zz_pair", &frame.id, fw),
    ));
    let strategy = FixedImport {
        target: imported.id.clone(),
        confidence: imp,
    };
    let resolver = ReferenceResolver::new(&ctx).with_imports(&strategy).with_frameworks(registry);
    let call = reference("fn:App/Caller.swift:caller:1", "zz_pair", ReferenceKind::Edge(EdgeKind::Calls), Language::Swift, "App/Caller.swift", 1);
    resolver.resolve_one(&call).map(|a| a.target_node_id)
}

#[test]
fn rit_part_a_a_framework_at_point_eight_beats_an_import_at_point_seven() {
    let (frame, _) = pair_targets();
    assert_eq!(pair_answer(0.8, 0.7), Some(frame.id));
}

#[test]
fn rit_part_a_an_import_at_point_eight_beats_a_framework_at_point_seven() {
    let (_, imported) = pair_targets();
    assert_eq!(pair_answer(0.7, 0.8), Some(imported.id));
}

#[test]
fn rit_part_a_a_framework_and_an_import_at_equal_point_eight_give_the_framework_the_answer() {
    // Discovery order: the framework candidate is pushed first, and the final pick keeps the first of equal confidences.
    let (frame, _) = pair_targets();
    assert_eq!(pair_answer(0.8, 0.8), Some(frame.id));
}

#[test]
fn rit_part_a_a4_a_configured_answer_keeps_its_override_kind_metadata_and_fan_out_through_create_edges_and_persist() {
    // Custom composition, labelled as such: `build_with` runs the driver and `create_edges`, and `persist` writes the
    // nodes and edges with `StoreBatch` and reads them back. Unlike `store_run`, it does not resolve pending store references.
    let primary = hand_node(NodeKind::Function, "zz_fan_primary", "zz_fan_primary", "App/Primary.swift", Language::Swift, 1);
    let second = hand_node(NodeKind::Function, "zz_fan_second", "zz_fan_second", "App/Second.swift", Language::Swift, 1);
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("configured")
            .languages(&[Language::Swift])
            .claims("zz_fan")
            .answers("zz_fan", &primary.id, 0.8)
            .edge_kind(EdgeKind::References)
            .metadata("role", "primary")
            .also_target(&second.id, "role", "second"),
    ));
    let built = Project::new()
        .src("App/Caller.swift", "func caller() { zz_fan() }\n")
        .node(primary.clone())
        .node(second.clone())
        .build_with(registry);
    let caller = built.named("caller")[0].id.clone();
    let original = built
        .resolved()
        .iter()
        .find(|r| r.original.reference_name == "zz_fan")
        .expect("the framework answer")
        .original
        .clone();
    let stored = persist(&built);
    let fan: Vec<&Edge> = stored
        .iter()
        .filter(|e| e.source == caller && e.kind == EdgeKind::References)
        .collect();
    let mut targets: Vec<&str> = fan.iter().map(|e| e.target.as_str()).collect();
    targets.sort();
    let mut expected = vec![primary.id.as_str(), second.id.as_str()];
    expected.sort();
    assert_eq!(targets, expected);
    for edge in &fan {
        let meta = edge.metadata.as_ref().expect("edge metadata");
        assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some("zz_fan"));
        assert_eq!(meta.get("refKind").and_then(|v| v.as_str()), Some("calls"));
        assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.8));
        assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
        assert_eq!(edge.kind, EdgeKind::References);
        assert_eq!(edge.line, Some(original.line));
        assert_eq!(edge.column, Some(original.column));
    }
    let text = |target: &str, key: &str| {
        fan.iter()
            .find(|e| e.target == target)
            .and_then(|e| e.metadata.as_ref())
            .and_then(|m| m.get(key))
            .and_then(|v| v.as_str())
            .map(str::to_string)
    };
    assert_eq!(text(&primary.id, "role").as_deref(), Some("primary"));
    assert_eq!(text(&second.id, "role").as_deref(), Some("second"));
    // The fork stamps `framework` on the primary target's metadata only (index.ts 1832); an also-target carries only its
    // own metadata entry (createEdges, index.ts 2051–2071).
    assert_eq!(text(&primary.id, "framework").as_deref(), Some("configured"));
    assert_eq!(text(&second.id, "framework"), None);
}

#[test]
fn rit_a_rust_use_rename_is_answered_by_the_scope_not_by_a_framework() {
    let decoy = hand_node(NodeKind::Function, "page", "page", "src/decoy.rs", Language::Rust, 1);
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("decoy")
            .languages(&[Language::Rust])
            .claims("page")
            .answers("page", &decoy.id, 0.95),
    ));
    let built = Project::new()
        .src("src/handlers.rs", "pub fn render() {}\n")
        .src("src/main.rs", "use crate::handlers::render as page;\nfn main() { page(); }\n")
        .node(decoy)
        .build_with(registry);
    assert_eq!(built.targets("main", EdgeKind::Calls), ["src/handlers.rs:render"]);
}

#[test]
fn rit_a_rust_local_binding_gives_no_answer_even_when_a_framework_would() {
    let decoy = hand_node(NodeKind::Function, "render", "render", "src/decoy.rs", Language::Rust, 1);
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("decoy")
            .languages(&[Language::Rust])
            .claims("render")
            .answers("render", &decoy.id, 0.95),
    ));
    let built = Project::new()
        .src("src/main.rs", "fn main() { let render = 1; render(); }\n")
        .node(decoy)
        .build_with(registry);
    assert!(built.targets("main", EdgeKind::Calls).is_empty());
}

#[test]
fn rit_a_framework_extraction_node_joins_the_project_graph() {
    let route = hand_node(NodeKind::Route, "GET /x", "x::route:/x", "App/A.swift", Language::Swift, 1);
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("extractor").languages(&[Language::Swift]).extracts(route),
    ));
    let built = Project::new()
        .src("App/A.swift", "func a() {}\n")
        .build_with(registry);
    let names: Vec<&str> = built.routes().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["GET /x"]);
}

/// The default registry plus one fake that claims `claim` in `language`, answers it with `target` at `confidence`,
/// and logs its detection, cache-clear and resolution calls.
fn claimer(language: Language, claim: &str, target: &str, confidence: f64, log: Log) -> FrameworkRegistry {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("claimer")
            .languages(&[language])
            .claims(claim)
            .answers(claim, target, confidence)
            .logged(log),
    ));
    registry
}

/// The Swift file that declares the nested protocol `Kit.Runner`.
const KIT: &str = "enum Kit {\n    protocol Runner {}\n}\n";

/// Reads `content` with the kernel, as an indexed file of `language`: its text and nodes go into `ctx`, and the
/// unresolved references the kernel gave it are returned.
fn read_file(ctx: &mut MemoryContext, path: &str, content: &str, language: Language) -> Vec<UnresolvedReference> {
    let found = extract_file(path, content, language).unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
    ctx.add_file(path, content);
    for n in found.nodes {
        ctx.add_node(n);
    }
    found.unresolved_references
}

/// The kernel's inheritance reference spelled `written`, as resolver input. The kernel gives a qualified Swift
/// inheritance entry as one dotted reference (`class QC: Kit.Runner` extends `Kit.Runner`, at the user type; kernel
/// swift.rs `extract_inheritance`, fork e338c283 `__tests__/swift-qualified-inheritance.test.ts` header), so the test
/// takes it as extracted.
fn dotted_supertype(refs: &[UnresolvedReference], written: &str, ctx: &MemoryContext) -> UnresolvedRef {
    let kernel = refs
        .iter()
        .find(|r| r.reference_name == written)
        .expect("the kernel's inheritance reference");
    UnresolvedRef::from_reference(kernel, ctx)
}

#[test]
fn rit_a_qualified_swift_supertype_is_the_type_its_path_names_before_any_framework_is_asked() {
    // Fork index.ts 1845–1857: a qualified Swift inheritance entry returns the type its path names, before the pre-filter
    // and before the framework strategy. The framework's own answer, at 0.95, is a decoy that must not be taken.
    let decoy = hand_node(NodeKind::Protocol, "zz_qual_decoy", "zz_qual_decoy", "App/Decoy.swift", Language::Swift, 1);
    let log: Log = Default::default();
    let mut ctx = MemoryContext::default();
    read_file(&mut ctx, "App/Kit.swift", KIT, Language::Swift);
    let uses = read_file(&mut ctx, "App/Uses.swift", "class QC: Kit.Runner {}\n", Language::Swift);
    ctx.add_node(decoy.clone());
    let supertype = dotted_supertype(&uses, "Kit.Runner", &ctx);
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(claimer(
        Language::Swift,
        "Kit.Runner",
        &decoy.id,
        0.95,
        log.clone(),
    ));
    let answer = resolver.resolve_one(&supertype).expect("the qualified entry's answer");
    let runner = ctx.get_nodes_by_name("Runner").first().expect("the nested protocol").id.clone();
    assert_eq!(answer.target_node_id, runner);
    assert_ne!(answer.resolved_by, ResolvedBy::Framework);
    let asked = log.lock().expect("the log").clone();
    assert!(asked.iter().all(|c| c != "resolve:Kit.Runner"), "{asked:?}");
}

#[test]
fn rit_a_qualified_swift_supertype_whose_path_names_no_type_is_no_answer_and_no_framework_is_asked() {
    // The same early return: `Missing` names no type, so the entry is no answer, and a framework that claims and answers
    // `Missing.Runner` is never asked (the log is the proof, not a count of answers). The indexed `Runner` is the namesake
    // a last-segment match would take, so the absence is the qualifier's doing.
    let decoy = hand_node(NodeKind::Protocol, "zz_miss_decoy", "zz_miss_decoy", "App/Decoy.swift", Language::Swift, 1);
    let log: Log = Default::default();
    let mut ctx = MemoryContext::default();
    read_file(&mut ctx, "App/Kit.swift", KIT, Language::Swift);
    let uses = read_file(&mut ctx, "App/Uses.swift", "class QC: Missing.Runner {}\n", Language::Swift);
    ctx.add_node(decoy.clone());
    assert!(!ctx.get_nodes_by_name("Runner").is_empty(), "the namesake is indexed");
    let supertype = dotted_supertype(&uses, "Missing.Runner", &ctx);
    let resolver = ReferenceResolver::new(&ctx).with_frameworks(claimer(
        Language::Swift,
        "Missing.Runner",
        &decoy.id,
        0.95,
        log.clone(),
    ));
    assert!(resolver.resolve_one(&supertype).is_none());
    let asked = log.lock().expect("the log").clone();
    assert!(asked.iter().all(|c| c != "resolve:Missing.Runner"), "{asked:?}");
}

/// A Swift type `Outer` with a nested `Inner`, and a call to `Inner` inside `Outer`'s own method `f`.
const OUTER: &str = "struct Outer {\n    struct Inner {}\n    func f() { Inner() }\n}\n";

#[test]
fn rit_a_framework_answer_to_a_nested_swift_type_is_dropped_outside_its_owner_and_kept_inside_it() {
    // swift type visibility: a nested type is named bare only from inside its owner. The caller in another file asks the
    // framework (the log), and the framework's answer for it is dropped.
    let probe = Project::new().src("App/Outer.swift", OUTER).build();
    let inner = probe.named("Inner").first().expect("the nested type").id.clone();
    let outside_log: Log = Default::default();
    let outside = Project::new()
        .src("App/Outer.swift", OUTER)
        .src("App/Caller.swift", "func caller() { Inner() }\n")
        .build_with(claimer(Language::Swift, "Inner", &inner, 0.8, outside_log.clone()));
    assert!(outside.resolved().iter().all(|r| r.original.file_path != "App/Caller.swift"));
    let asked = outside_log.lock().expect("the log").clone();
    assert!(asked.iter().any(|c| c == "resolve:Inner"), "{asked:?}");
    let inside = Project::new()
        .src("App/Outer.swift", OUTER)
        .build_with(claimer(Language::Swift, "Inner", &inner, 0.8, Default::default()));
    assert!(inside
        .resolved()
        .iter()
        .any(|r| r.original.file_path == "App/Outer.swift" && r.original.reference_name == "Inner" && r.target_node_id == inner));
}

#[test]
fn rit_a_framework_answer_to_a_swift_extension_is_never_the_extension_node() {
    // Fork index.ts 1474–1481: a Swift type reference never lands on an `extension X {}` node. The extension is on line 2;
    // the answer for the reference from another file is the declared struct on line 1.
    const EXTENDED: &str = "struct Outer {}\nextension Outer {}\n";
    let probe = Project::new().src("App/Outer.swift", EXTENDED).build();
    let declared = probe.named("Outer").into_iter().find(|n| n.start_line == 1).expect("the struct").id.clone();
    let extension = probe.named("Outer").into_iter().find(|n| n.start_line == 2).expect("the extension").id.clone();
    let built = Project::new()
        .src("App/Outer.swift", EXTENDED)
        .src("App/Caller.swift", "func caller() { Outer() }\n")
        .build_with(claimer(Language::Swift, "Outer", &extension, 0.8, Default::default()));
    let answer = built
        .resolved()
        .iter()
        .find(|r| r.original.file_path == "App/Caller.swift")
        .map(|r| r.target_node_id.clone());
    assert_ne!(answer.as_deref(), Some(extension.as_str()));
    assert_eq!(answer, Some(declared));
}

#[test]
fn rit_a_framework_answer_to_a_rust_call_outside_scope_is_dropped_and_the_same_call_in_scope_is_kept() {
    // The Rust scope gate (`gate_rust_scope`): a bare name reaches only what is in scope. Without the `use` the
    // framework's answer is dropped; with it, the same answer is kept.
    let probe = Project::new().src("src/handlers.rs", "pub fn render() {}\n").build();
    let render = probe.named("render").first().expect("the function").id.clone();
    let outside = Project::new()
        .src("src/handlers.rs", "pub fn render() {}\n")
        .src("src/main.rs", "fn main() { render(); }\n")
        .build_with(claimer(Language::Rust, "render", &render, 0.8, Default::default()));
    assert!(outside.targets("main", EdgeKind::Calls).is_empty());
    let in_scope = Project::new()
        .src("src/handlers.rs", "pub fn render() {}\n")
        .src("src/main.rs", "use crate::handlers::render;\nfn main() { render(); }\n")
        .build_with(claimer(Language::Rust, "render", &render, 0.8, Default::default()));
    assert_eq!(in_scope.targets("main", EdgeKind::Calls), ["src/handlers.rs:render"]);
}

#[test]
fn rit_a_framework_answer_to_a_generic_parameter_is_dropped_inside_the_generic_and_kept_outside_it() {
    // gate_type_parameter (fork index.ts 1474–1484): a name a declaration around the reference declares as a type parameter
    // is that parameter. `Item` is `Box`'s parameter inside `Box`, and the struct `Item` outside it.
    const BOX: &str = "struct Box<Item> {\n    func f(x: Item) {}\n}\n";
    let probe = Project::new().src("App/Box.swift", BOX).build();
    let f = probe.named("f").first().expect("the method").id.clone();
    let item = hand_node(NodeKind::Struct, "Item", "Item", "App/Item.swift", Language::Swift, 1);
    let user = hand_node(NodeKind::Function, "use", "use", "App/Use.swift", Language::Swift, 1);
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("generic")
            .languages(&[Language::Swift])
            .claims("Item")
            .answers("Item", &item.id, 0.8)
            .extracts_reference(reference(&f, "Item", ReferenceKind::Edge(EdgeKind::References), Language::Swift, "App/Box.swift", 2))
            .extracts_reference(reference(&user.id, "Item", ReferenceKind::Edge(EdgeKind::References), Language::Swift, "App/Use.swift", 1)),
    ));
    let built = Project::new()
        .src("App/Box.swift", BOX)
        .indexed("App/Use.swift", "func use(x: Item) {}\n")
        .node(item.clone())
        .node(user.clone())
        .build_with(registry);
    assert!(built.resolved().iter().all(|r| r.original.from_node_id != f));
    let outside = built
        .resolved()
        .iter()
        .find(|r| r.original.from_node_id == user.id)
        .map(|r| r.target_node_id.clone());
    assert_eq!(outside, Some(item.id.clone()));
}

#[test]
fn rit_a_swift_member_of_a_native_base_resolves_through_a_subclass_recorded_before_the_call() {
    // The supertype edge (`Derived: Base`) is a prerequisite: `Project` records it in the context before the call
    // through `Derived`'s typed parameter is resolved, so `run` is found on the base it inherits from.
    let built = Project::new()
        .src("App/Base.swift", "class Base {\n    func run() {}\n}\n")
        .src("App/Derived.swift", "class Derived: Base {}\n")
        .src("App/Use.swift", "func use(d: Derived) {\n    d.run()\n}\n")
        .build();
    assert_eq!(built.targets("use", EdgeKind::Calls), ["App/Base.swift:Base::run"]);
}

/// Rust for the Answer(None) case: `shared` is typed `Rc<Widget>`, so `clone` is the wrapper's own std method (line 4).
const RC_CLONE: &str = "struct Widget {}\nfn caller() {\n    let shared: Rc<Widget> = make_shared();\n    shared.clone();\n}\n";

/// Rust for the shared-fallback cases: `Widget::tally` is the one project method `tally` (line 3), and `shared` is bound by
/// `let` to a call no file declares (`TALLY_UNREAD`, the call on line 7) or not bound at all (`TALLY_UNBOUND`, line 6).
const TALLY_UNREAD: &str = "struct Widget {}\nimpl Widget {\n    fn tally(&self) {}\n}\nfn caller() {\n    let shared = make_shared();\n    shared.tally();\n}\n";
const TALLY_UNBOUND: &str = "struct Widget {}\nimpl Widget {\n    fn tally(&self) {}\n}\nfn caller() {\n    shared.tally();\n}\n";

/// The id of the first indexed node named `name` in `ctx`; panics when there is none.
fn id_named(ctx: &MemoryContext, name: &str) -> String {
    ctx.get_nodes_by_name(name).first().unwrap_or_else(|| panic!("the {name} node")).id.clone()
}

#[test]
fn rit_a_rust_receiver_typed_to_a_std_wrapper_is_answered_none_and_the_framework_still_answers() {
    // Answer(None): the exclusive Rust decision reads `shared: Rc<Widget>` and finds `clone` std-owned on that wrapper
    // (rust_typed_method_call, `Some(None)`), so match_reference answers None (match_reference.rs 81–83). The witness is
    // MODELLED: a node whose qualified name is `shared.clone`, not a parsed declaration. The public qualified matcher
    // selects it on its own, so the None is the Rust authority's. The framework's 0.8 is applicable and logged, and it
    // wins: the later ordinary authority does not erase the earlier framework answer.
    let mut ctx = MemoryContext::default();
    read_file(&mut ctx, "src/main.rs", RC_CLONE, Language::Rust);
    let caller = id_named(&ctx, "caller");
    let witness = hand_node(NodeKind::Method, "clone", "shared.clone", "src/main.rs", Language::Rust, 4);
    let decoy = hand_node(NodeKind::Function, "zz_clone_decoy", "zz_clone_decoy", "src/decoy.rs", Language::Rust, 1);
    ctx.add_node(witness.clone());
    ctx.add_node(decoy.clone());
    let call = reference(&caller, "shared.clone", ReferenceKind::Edge(EdgeKind::Calls), Language::Rust, "src/main.rs", 4);
    let (swift, rust) = (SwiftMemo::default(), RustMemo::default());
    let witnessed = match_by_qualified_name(&call, &ctx, &GoMemo::default()).expect("the modelled witness");
    assert_eq!(witnessed.target_node_id, witness.id);
    assert!(match_reference(&call, &ctx, &swift, &rust, &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new()).is_none());
    let log: Log = Default::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("typed-claim")
            .languages(&[Language::Rust])
            .claims("shared.clone")
            .answers("shared.clone", &decoy.id, 0.8)
            .logged(log.clone()),
    ));
    let answer = ReferenceResolver::new(&ctx)
        .with_frameworks(registry)
        .resolve_one(&call)
        .expect("the framework answer");
    assert_eq!(answer.target_node_id, decoy.id);
    assert_eq!(answer.resolved_by, ResolvedBy::Framework);
    assert_eq!(answer.confidence, 0.8);
    let asked = log.lock().expect("the log").clone();
    assert!(asked.iter().any(|c| c == "resolve:shared.clone"), "{asked:?}");
}

#[test]
fn rit_a_rust_receiver_whose_binding_type_is_unread_leaves_the_shared_witness_to_the_driver_order() {
    // Unread: `shared` is bound by `let shared = make_shared();`, and no file declares `make_shared`, so the binding's type
    // cannot be read and its line is kept as evidence (RustCallResult::Unread, match_reference.rs 84). The shared name
    // strategy then picks the one method `tally` at 0.7, which public matching selects. That beats the applicable
    // framework's lower 0.6: the driver keeps the higher ordinary candidate.
    let mut ctx = MemoryContext::default();
    read_file(&mut ctx, "src/main.rs", TALLY_UNREAD, Language::Rust);
    let caller = id_named(&ctx, "caller");
    let tally = id_named(&ctx, "tally");
    let decoy = hand_node(NodeKind::Function, "zz_low_tally", "zz_low_tally", "src/decoy.rs", Language::Rust, 1);
    ctx.add_node(decoy.clone());
    let call = reference(&caller, "shared.tally", ReferenceKind::Edge(EdgeKind::Calls), Language::Rust, "src/main.rs", 7);
    let public = match_reference(&call, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .expect("the shared witness");
    assert_eq!(public.target_node_id, tally);
    assert_eq!(public.confidence, 0.7);
    let log: Log = Default::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("lower-claim")
            .languages(&[Language::Rust])
            .claims("shared.tally")
            .answers("shared.tally", &decoy.id, 0.6)
            .logged(log.clone()),
    ));
    let answer = ReferenceResolver::new(&ctx)
        .with_frameworks(registry)
        .resolve_one(&call)
        .expect("an answer");
    assert_eq!(answer.target_node_id, tally);
    assert_ne!(answer.resolved_by, ResolvedBy::Framework);
    assert_eq!(answer.confidence, 0.7);
    let asked = log.lock().expect("the log").clone();
    assert!(asked.iter().any(|c| c == "resolve:shared.tally"), "{asked:?}");
}

#[test]
fn rit_a_rust_receiver_with_no_binding_ties_the_shared_witness_and_the_framework_keeps_the_tie() {
    // NotApplicable: no `let` binds `shared`, so the exclusive reader has no binding to read (RustCallResult::NotApplicable,
    // match_reference.rs 85). The same shared witness `tally` answers at 0.7, and the applicable framework answers at
    // the same 0.7. The framework is the first candidate, and higher_confidence keeps the first of equal confidences.
    let mut ctx = MemoryContext::default();
    read_file(&mut ctx, "src/main.rs", TALLY_UNBOUND, Language::Rust);
    let caller = id_named(&ctx, "caller");
    let tally = id_named(&ctx, "tally");
    let decoy = hand_node(NodeKind::Function, "zz_tie_tally", "zz_tie_tally", "src/decoy.rs", Language::Rust, 1);
    ctx.add_node(decoy.clone());
    let call = reference(&caller, "shared.tally", ReferenceKind::Edge(EdgeKind::Calls), Language::Rust, "src/main.rs", 6);
    let public = match_reference(&call, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .expect("the shared witness");
    assert_eq!(public.target_node_id, tally);
    assert_eq!(public.confidence, 0.7);
    let log: Log = Default::default();
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(
        Fake::new("tie-claim")
            .languages(&[Language::Rust])
            .claims("shared.tally")
            .answers("shared.tally", &decoy.id, 0.7)
            .logged(log.clone()),
    ));
    let answer = ReferenceResolver::new(&ctx)
        .with_frameworks(registry)
        .resolve_one(&call)
        .expect("an answer");
    assert_eq!(answer.target_node_id, decoy.id);
    assert_eq!(answer.resolved_by, ResolvedBy::Framework);
    assert_eq!(answer.confidence, 0.7);
    let asked = log.lock().expect("the log").clone();
    assert!(asked.iter().any(|c| c == "resolve:shared.tally"), "{asked:?}");
}
