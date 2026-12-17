// codechi:test zit
//! Every maintenance refusal and cancellation boundary is classified explicitly.

use persistence_kit::maintenance::{MaintenanceError, MaintenancePhase, MaintenanceReport};

use super::maintenance_outcome::maintenance_outcome;
use super::truncate_outcome::TruncateOutcome;

#[test]
fn an_open_transaction_is_refused() {
    assert_eq!(
        maintenance_outcome(&Err(MaintenanceError::NotQuiescent {
            reason: "open transaction".into(),
        })),
        TruncateOutcome::Refused
    );
}

#[test]
fn insufficient_disk_capacity_is_refused() {
    assert_eq!(
        maintenance_outcome(&Err(MaintenanceError::InsufficientDiskCapacity {
            required_bytes: 4096,
            available_bytes: 0,
        })),
        TruncateOutcome::Refused
    );
}

#[test]
fn a_backend_failure_is_refused() {
    assert_eq!(
        maintenance_outcome(&Err(MaintenanceError::BackendFailure {
            reason: "checkpoint failed".into(),
        })),
        TruncateOutcome::Refused
    );
}

#[test]
fn cancellation_before_or_beyond_the_vacuum_boundary_is_refused() {
    for at_phase in [
        MaintenancePhase::Preflight,
        MaintenancePhase::WalCheckpoint,
        MaintenancePhase::Introspection,
    ] {
        assert_eq!(
            maintenance_outcome(&Err(MaintenanceError::Cancelled { at_phase })),
            TruncateOutcome::Refused,
            "{at_phase:?}"
        );
    }
}

#[test]
fn cancellation_at_vacuum_means_the_checkpoint_ran() {
    assert_eq!(
        maintenance_outcome(&Err(MaintenanceError::Cancelled {
            at_phase: MaintenancePhase::Vacuum,
        })),
        TruncateOutcome::Checkpointed
    );
}

#[test]
fn an_unexpected_success_is_refused() {
    assert_eq!(
        maintenance_outcome(&Ok(MaintenanceReport::no_op("sqlite", "unexpected success"))),
        TruncateOutcome::Refused
    );
}
