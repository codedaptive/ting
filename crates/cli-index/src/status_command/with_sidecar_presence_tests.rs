// codechi:test zut
use super::render_status_text_tests::facts;
use super::sidecar_presence::SidecarPresence;
use super::with_sidecar_presence::with_sidecar_presence;

struct StandIn(bool);

impl SidecarPresence for StandIn {
    fn sidecar_present(&self) -> bool {
        self.0
    }
}

#[test]
fn with_sidecar_presence_takes_the_fact_from_presence_alone() {
    for present in [true, false] {
        let mut original = facts();
        original.search_sidecar_present = !present;
        original.files = 7;
        original.wal_bytes = 11;
        let mut expected = original.clone();
        expected.search_sidecar_present = present;
        assert_eq!(with_sidecar_presence(original, &StandIn(present)), expected, "present {present}");
    }
}
