// codechi:test zit
use super::*;
use crate::explore::session::ExploreLineRange;
use crate::explore::source::SourcePart;
use crate::explore::source::BARE_GAP_MARKER;
#[test]
fn disjoint_parts_share_the_funded_bare_marker() {
    let parts = [
        SourcePart {
            range: ExploreLineRange { start: 1, end: 1 },
            text: "a".into(),
        },
        SourcePart {
            range: ExploreLineRange { start: 5, end: 5 },
            text: "b".into(),
        },
    ];
    assert_eq!(bare_section_text(&parts), format!("a{BARE_GAP_MARKER}b"));
}
