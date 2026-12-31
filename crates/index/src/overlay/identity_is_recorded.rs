use ::store::identity::{IdentityRecord, RecordedIdentity};

pub(super) fn identity_is_recorded(now: Option<&IdentityRecord>, recorded: Option<&RecordedIdentity>) -> bool {
    match (now, recorded) {
        (None, _) => true,
        (
            Some(IdentityRecord::Own { generation, inputs, .. }),
            Some(RecordedIdentity::Own { generation: held, inputs: read }),
        ) => generation == held && inputs == read,
        _ => false,
    }
}
