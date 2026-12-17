// codechi:test zit
use super::super::builder_test_support::idle_shared;
use super::release_registrations::release_registrations;
use super::StepOutcome;

#[test]
fn releases_only_the_windows_registration_and_removes_results_at_zero_waiters() {
    let (shared, _) = idle_shared("release-maintenance-registrations");
    let mut state = shared.lock();
    for (id, count) in [("window-only", 1), ("shared", 2), ("other-window", 1)] {
        state.waiters.insert(id.into(), count);
        state.outcomes.insert(id.into(), Ok(None));
        state.maintenance.insert(id.into(), StepOutcome::Done(id.into()));
    }

    release_registrations(&mut state, &["window-only".into(), "shared".into()]);

    assert!(!state.waiters.contains_key("window-only"));
    assert!(!state.outcomes.contains_key("window-only"));
    assert!(!state.maintenance.contains_key("window-only"));
    assert_eq!(state.waiters.get("shared"), Some(&1));
    assert_eq!(state.outcomes.get("shared"), Some(&Ok(None)));
    assert_eq!(state.maintenance.get("shared"), Some(&StepOutcome::Done("shared".into())));
    assert_eq!(state.waiters.get("other-window"), Some(&1));
    assert_eq!(state.outcomes.get("other-window"), Some(&Ok(None)));
    assert_eq!(state.maintenance.get("other-window"), Some(&StepOutcome::Done("other-window".into())));

    release_registrations(&mut state, &["shared".into()]);

    assert!(!state.waiters.contains_key("shared"));
    assert!(!state.outcomes.contains_key("shared"));
    assert!(!state.maintenance.contains_key("shared"));
    assert_eq!(state.waiters.len(), 1);
    assert_eq!(state.outcomes.len(), 1);
    assert_eq!(state.maintenance.len(), 1);
    assert_eq!(state.waiters.get("other-window"), Some(&1));
    assert_eq!(state.outcomes.get("other-window"), Some(&Ok(None)));
    assert_eq!(state.maintenance.get("other-window"), Some(&StepOutcome::Done("other-window".into())));
}
