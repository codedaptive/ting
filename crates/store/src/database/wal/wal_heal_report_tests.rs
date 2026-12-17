// codechi:test zut
//! `WalHealReport`: copies, and compares by its three fields.

use super::wal_heal_report::WalHealReport;

#[test]
fn copies_and_compares_by_fields() {
    let report = WalHealReport {
        healed: true,
        before_bytes: 200,
        after_bytes: 0,
    };
    let copied = report;
    assert_eq!(copied, report);
    assert_ne!(
        WalHealReport {
            healed: false,
            ..report
        },
        report
    );
    assert_ne!(
        WalHealReport {
            before_bytes: 201,
            ..report
        },
        report
    );
    assert_ne!(
        WalHealReport {
            after_bytes: 1,
            ..report
        },
        report
    );
}
