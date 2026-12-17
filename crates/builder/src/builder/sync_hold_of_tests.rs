// codechi:test zit
mod unit {
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;
    use super::super::sync_hold::SyncHold;

    // An absent hold is not held.
    #[test]
    fn s139_absent_is_not_held() {
        assert_eq!(SyncHold::of(None, false), SyncHold::NotHeld);
    }

    // A closed opening hold is not held.
    #[test]
    fn s139_closed_is_not_held() {
        let mut hold = Hold::opening(17);
        hold.closed = true;
        assert_eq!(SyncHold::of(Some(&hold), false), SyncHold::NotHeld);
    }

    // Closing takes precedence over the Held phase.
    #[test]
    fn s139_closed_held_is_not_held() {
        let mut hold = Hold::opening(17);
        hold.phase = HoldPhase::Held;
        hold.closed = true;
        assert_eq!(SyncHold::of(Some(&hold), false), SyncHold::NotHeld);
    }

    // A failed open is not held.
    #[test]
    fn s139_failed_open_is_not_held() {
        let mut hold = Hold::opening(17);
        hold.phase = HoldPhase::Failed("open failed".into());
        assert_eq!(SyncHold::of(Some(&hold), false), SyncHold::NotHeld);
    }

    // An opening hold during stop is not held.
    #[test]
    fn s139_opening_while_stopping_is_not_held() {
        let hold = Hold::opening(17);
        assert_eq!(SyncHold::of(Some(&hold), true), SyncHold::NotHeld);
    }

    // An opening hold waits when the service is not stopping.
    #[test]
    fn s139_opening_without_stop_waits() {
        let hold = Hold::opening(17);
        assert_eq!(SyncHold::of(Some(&hold), false), SyncHold::Wait);
    }

    // A held root syncs with its own generation even during stop.
    #[test]
    fn s139_held_syncs_with_generation() {
        let mut hold = Hold::opening(17);
        hold.phase = HoldPhase::Held;
        assert_eq!(SyncHold::of(Some(&hold), true), SyncHold::Sync { generation: 17 });
    }
}

// `HoldPhase::Foreign` carries a `std::time::Instant`, which only the clock can make, so this case is not a unit test.
mod integration {
    use std::time::Instant;

    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;
    use super::super::sync_hold::SyncHold;

    // A foreign hold remains foreign even during stop.
    #[test]
    fn s139_foreign_stays_foreign_while_stopping() {
        let mut hold = Hold::opening(17);
        hold.phase = HoldPhase::Foreign { next_try: Instant::now() };
        assert_eq!(SyncHold::of(Some(&hold), true), SyncHold::Foreign);
    }
}
