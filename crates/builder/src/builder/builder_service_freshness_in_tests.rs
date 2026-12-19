// codechi:test zit
//! Tests of `BuilderService::freshness_in`: holds put in the service's state by hand (no watcher, so the state is
//! fixed), one root held only in the named folder `cg-alt`.

use super::builder_freshness::BuilderFreshness;
use super::builder_test_support::service;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;

#[test]
#[ignore = "wide: starts a BuilderService whose dispatcher thread and real queue file run beside the hold the test plants, so the answer races the service's own threads"]
fn freshness_in_answers_only_the_hold_of_that_folder() {
    let (service, _) = service("service-freshness-in");
    let mut hold = Hold::opening(1);
    hold.phase = HoldPhase::Held;
    service.shared.lock().holds.insert(HoldKey { root: "/r".into(), folder: Some("cg-alt".into()) }, hold);
    let held = BuilderFreshness {
        root: "/r".into(),
        watching: false,
        caught_up: false,
        degraded_reason: None,
        recovering: false,
        pending_files: vec![],
    };
    let rows: [(Option<&str>, Option<BuilderFreshness>); 4] =
        [(Some("cg-alt"), Some(held.clone())), (Some(" cg-alt "), Some(held)), (None, None), (Some("cg-other"), None)];
    for (folder, expected) in rows {
        assert_eq!(service.freshness_in(std::path::Path::new("/r"), folder), expected, "{folder:?}");
    }
}
