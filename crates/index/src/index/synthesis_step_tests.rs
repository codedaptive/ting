// codechi:test rit
use std::cell::RefCell;
use std::collections::BTreeMap;

use ::resolve::store_driver::StoreResolution;
use ::resolve::synthesis::synth_passes;
use ::store::{GraphCounts, StoreError};

use super::synthesis_step::synthesis_step;
use super::{new_index_result, IndexPhase, IndexProgress, IndexResult, ResolutionOutcome};

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Progress(IndexProgress),
    Call(&'static str),
}

fn resolved_result() -> IndexResult {
    let mut result = new_index_result(4, 1.0);
    let mut run = StoreResolution {
        stopped: false,
        counts: GraphCounts { edges: 10, ..GraphCounts::default() },
        ..StoreResolution::default()
    };
    run.stats.by_method.insert("existing".into(), 8);
    result.resolution = ResolutionOutcome::Ran(run);
    result.edges_created = 7;
    result.warnings.push("earlier warning".into());
    result
}

#[test]
fn zut_linking_progress_surrounds_successful_synthesis_before_settle() {
    let mut result = resolved_result();
    let events = RefCell::new(Vec::new());
    let total = synth_passes().len();
    synthesis_step(
        &mut result,
        &mut |progress| events.borrow_mut().push(Event::Progress(progress.clone())),
        || { events.borrow_mut().push(Event::Call("synthesize")); Ok(3) },
        || { events.borrow_mut().push(Event::Call("settle")); Ok(()) },
        || { events.borrow_mut().push(Event::Call("edge_count")); Ok(12) },
    );

    assert_eq!(*events.borrow(), [
        Event::Progress(IndexProgress { phase: IndexPhase::Linking, current: 0, total, current_file: None }),
        Event::Call("synthesize"),
        Event::Progress(IndexProgress { phase: IndexPhase::Linking, current: total, total, current_file: None }),
        Event::Call("settle"),
        Event::Call("edge_count"),
    ]);
}

#[test]
fn zut_linking_total_is_the_ported_synthesis_pass_count() {
    let mut result = resolved_result();
    let mut reports = Vec::new();
    synthesis_step(
        &mut result,
        &mut |progress| reports.push(progress.clone()),
        || Ok(3),
        || Ok(()),
        || Ok(12),
    );

    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0].total, synth_passes().len());
    assert_eq!(reports[1].total, synth_passes().len());
}

#[test]
fn zut_linking_progress_stops_after_synthesis_error() {
    let mut result = resolved_result();
    let events = RefCell::new(Vec::new());
    synthesis_step(
        &mut result,
        &mut |progress| events.borrow_mut().push(Event::Progress(progress.clone())),
        || {
            events.borrow_mut().push(Event::Call("synthesize"));
            Err(StoreError::NoIndex { path: "x".into() })
        },
        || { events.borrow_mut().push(Event::Call("settle")); Ok(()) },
        || { events.borrow_mut().push(Event::Call("edge_count")); Ok(12) },
    );

    assert_eq!(*events.borrow(), [
        Event::Progress(IndexProgress {
            phase: IndexPhase::Linking,
            current: 0,
            total: synth_passes().len(),
            current_file: None,
        }),
        Event::Call("synthesize"),
        Event::Call("edge_count"),
    ]);
}

#[test]
fn successful_synthesis_updates_statistics_and_edge_delta_in_order() {
    let mut result = resolved_result();
    result.success = true;
    let calls = RefCell::new(Vec::new());
    synthesis_step(
        &mut result,
        &mut |_| {},
        || { calls.borrow_mut().push("synthesize"); Ok(3) },
        || { calls.borrow_mut().push("settle"); Ok(()) },
        || { calls.borrow_mut().push("edge_count"); Ok(12) },
    );

    assert_eq!(*calls.borrow(), ["synthesize", "settle", "edge_count"]);
    assert!(result.success);
    assert_eq!(result.edges_created, 9);
    assert_eq!(result.warnings, ["earlier warning"]);
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(
        run.stats.by_method,
        BTreeMap::from([("callback-synthesis".into(), 3), ("existing".into(), 8)])
    );
}

#[test]
fn written_count_is_independent_of_the_edge_delta() {
    let mut result = resolved_result();
    synthesis_step(&mut result, &mut |_| {}, || Ok(5), || Ok(()), || Ok(12));

    assert_eq!(result.edges_created, 9);
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(run.stats.by_method.get("callback-synthesis"), Some(&5));
}

#[test]
fn falling_store_edge_count_saturates_the_delta_at_zero() {
    let mut result = resolved_result();
    synthesis_step(&mut result, &mut |_| {}, || Ok(3), || Ok(()), || Ok(8));

    assert_eq!(result.edges_created, 7);
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(run.stats.by_method.get("callback-synthesis"), Some(&3));
}

#[test]
fn synthesis_error_still_counts_partial_edges_and_warns() {
    let mut result = resolved_result();
    result.success = true;
    let resolution_before = result.resolution.clone();
    let calls = RefCell::new(Vec::new());
    synthesis_step(
        &mut result,
        &mut |_| {},
        || { calls.borrow_mut().push("synthesize"); Err(StoreError::NoIndex { path: "x".into() }) },
        || { calls.borrow_mut().push("settle"); Ok(()) },
        || { calls.borrow_mut().push("edge_count"); Ok(12) },
    );

    assert_eq!(*calls.borrow(), ["synthesize", "edge_count"]);
    assert!(result.success);
    assert_eq!(result.resolution, resolution_before);
    assert_eq!(result.edges_created, 9);
    assert_eq!(result.warnings.len(), 2);
    assert_eq!(result.warnings[0], "earlier warning");
    assert!(result.warnings[1].contains("callback synthesis"));
    assert!(result.warnings[1].contains(&StoreError::NoIndex { path: "x".into() }.to_string()));
}

#[test]
fn edge_count_error_keeps_synthesis_statistics_and_warns() {
    let mut result = resolved_result();
    result.success = true;
    let calls = RefCell::new(Vec::new());
    synthesis_step(
        &mut result,
        &mut |_| {},
        || { calls.borrow_mut().push("synthesize"); Ok(3) },
        || { calls.borrow_mut().push("settle"); Ok(()) },
        || { calls.borrow_mut().push("edge_count"); Err(StoreError::NoIndex { path: "y".into() }) },
    );

    assert_eq!(*calls.borrow(), ["synthesize", "settle", "edge_count"]);
    assert!(result.success);
    assert_eq!(result.edges_created, 7);
    assert_eq!(result.warnings.len(), 2);
    assert_eq!(result.warnings[0], "earlier warning");
    assert!(result.warnings[1].contains("edge count"));
    assert!(result.warnings[1].contains(&StoreError::NoIndex { path: "y".into() }.to_string()));
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(run.stats.by_method.get("callback-synthesis"), Some(&3));
    assert_eq!(run.stats.by_method.get("existing"), Some(&8));
}

#[test]
fn settle_error_warns_and_still_counts_edges() {
    let mut result = resolved_result();
    result.success = true;
    let calls = RefCell::new(Vec::new());
    synthesis_step(
        &mut result,
        &mut |_| {},
        || { calls.borrow_mut().push("synthesize"); Ok(3) },
        || { calls.borrow_mut().push("settle"); Err(StoreError::NoIndex { path: "flag".into() }) },
        || { calls.borrow_mut().push("edge_count"); Ok(12) },
    );

    assert_eq!(*calls.borrow(), ["synthesize", "settle", "edge_count"]);
    assert!(result.success);
    assert_eq!(result.edges_created, 9);
    assert_eq!(result.warnings, ["earlier warning", "callback synthesis pending flag failed: no index at flag"]);
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(run.stats.by_method, BTreeMap::from([
        ("callback-synthesis".into(), 3), ("existing".into(), 8),
    ]));
}

#[test]
fn settle_warning_precedes_edge_count_warning() {
    let mut result = resolved_result();
    result.success = true;
    let calls = RefCell::new(Vec::new());
    synthesis_step(
        &mut result,
        &mut |_| {},
        || { calls.borrow_mut().push("synthesize"); Ok(3) },
        || { calls.borrow_mut().push("settle"); Err(StoreError::NoIndex { path: "flag".into() }) },
        || { calls.borrow_mut().push("edge_count"); Err(StoreError::NoIndex { path: "edges".into() }) },
    );

    assert_eq!(*calls.borrow(), ["synthesize", "settle", "edge_count"]);
    assert!(result.success);
    assert_eq!(result.edges_created, 7);
    assert_eq!(result.warnings, [
        "earlier warning",
        "callback synthesis pending flag failed: no index at flag",
        "callback synthesis edge count failed: no index at edges",
    ]);
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(run.stats.by_method.get("callback-synthesis"), Some(&3));
}

#[test]
fn both_errors_produce_separate_warnings() {
    let mut result = resolved_result();
    result.success = true;
    let resolution_before = result.resolution.clone();
    let calls = RefCell::new(Vec::new());
    synthesis_step(
        &mut result,
        &mut |_| {},
        || { calls.borrow_mut().push("synthesize"); Err(StoreError::NoIndex { path: "x".into() }) },
        || { calls.borrow_mut().push("settle"); Ok(()) },
        || { calls.borrow_mut().push("edge_count"); Err(StoreError::NoIndex { path: "y".into() }) },
    );

    assert_eq!(*calls.borrow(), ["synthesize", "edge_count"]);
    assert!(result.success);
    assert_eq!(result.resolution, resolution_before);
    assert_eq!(result.edges_created, 7);
    assert_eq!(result.warnings.len(), 3);
    assert_eq!(result.warnings[0], "earlier warning");
    assert!(result.warnings[1..].iter().any(|warning| {
        warning.contains("callback synthesis")
            && warning.contains(&StoreError::NoIndex { path: "x".into() }.to_string())
    }));
    assert!(result.warnings[1..].iter().any(|warning| {
        warning.contains("edge count")
            && warning.contains(&StoreError::NoIndex { path: "y".into() }.to_string())
    }));
}

#[test]
fn not_run_resolution_skips_synthesis_without_changing_result() {
    let mut result = new_index_result(4, 1.0);
    result.resolution = ResolutionOutcome::NotRun { reason: "disabled".into() };
    let before = result.clone();
    synthesis_step(
        &mut result,
        &mut |_| panic!("progress must not be reported"),
        || panic!("synthesis must not run"),
        || panic!("settle must not run"),
        || panic!("edge count must not run"),
    );
    assert_eq!(result, before);
}

#[test]
fn failed_resolution_skips_synthesis_without_changing_result() {
    let mut result = new_index_result(4, 1.0);
    result.resolution = ResolutionOutcome::Failed { error: "resolution failed".into() };
    let before = result.clone();
    synthesis_step(
        &mut result,
        &mut |_| panic!("progress must not be reported"),
        || panic!("synthesis must not run"),
        || panic!("settle must not run"),
        || panic!("edge count must not run"),
    );
    assert_eq!(result, before);
}
