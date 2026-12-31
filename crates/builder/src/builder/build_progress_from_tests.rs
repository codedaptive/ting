// codechi:test rit
use super::BuildProgress;
use ::index::{IndexPhase, IndexProgress};

#[test]
fn a_report_maps_to_the_wire_and_back_field_for_field_in_every_phase() {
    let rows = [
        (IndexPhase::Scanning, 1000, 0, Some("src/z.rs")),
        (IndexPhase::Parsing, 12, 40, Some("src/a.rs")),
        (IndexPhase::Storing, 40, 40, None),
        (IndexPhase::Resolving, 7, 300, None),
        (IndexPhase::Linking, 0, 0, None),
    ];
    for (phase, current, total, file) in rows {
        let report = IndexProgress { phase, current, total, current_file: file.map(str::to_string) };
        let wire = BuildProgress::from(&report);
        let expected = BuildProgress { phase, current, total, current_file: file.map(str::to_string) };
        assert_eq!(wire, expected, "{phase:?}");
        assert_eq!(IndexProgress::from(wire), report, "{phase:?}");
    }
}
