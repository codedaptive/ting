use super::own_text::own_text;
use crate::identity::RecordedIdentity;

pub(super) fn recorded_text(record: RecordedIdentity) -> String {
    match record {
        RecordedIdentity::Graph { identity, .. } => identity,
        RecordedIdentity::Own { generation, .. } => own_text(&generation),
    }
}
