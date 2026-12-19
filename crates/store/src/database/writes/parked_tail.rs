use ::shared::ReferenceKind;
use crate::reference_tail::reference_name_tail;

pub(in crate::database) fn parked_tail(
    reference_name: &str,
    reference_kind: ReferenceKind,
) -> (String, i64) {
    let tail = reference_name_tail(reference_name, Some(reference_kind.as_str()));
    let parked = i64::from(tail.starts_with("module:"));
    (tail, parked)
}
