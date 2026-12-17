// codechi:test rit
use ::shared::NodeKind;

use super::is_segmentable_kind::is_segmentable_kind;

#[test]
fn zut_segment_vocab_file_and_import_are_refused_every_other_kind_accepted() {
    for kind in NodeKind::ALL {
        let refused = matches!(kind.as_str(), "file" | "import");
        assert_eq!(is_segmentable_kind(*kind), !refused, "{kind}");
    }
}
