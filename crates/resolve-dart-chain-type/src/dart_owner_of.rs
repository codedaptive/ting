//! `dart_owner_of`: which of the types named like a chain's value it is.

use crate::dart_value::DartValue;
use shared_model::Node;

/// Which of the types named like `value` it is (fork `dartOwnerOf`, `name-matcher.ts:5710-5712`): the one its `owner`
/// file declares, when the chain said; `None` takes them all.
pub(crate) fn dart_owner_of(value: &DartValue) -> Option<Box<dyn Fn(&Node) -> bool + '_>> {
    let owner = value.owner.as_deref()?;
    Some(Box::new(move |t: &Node| t.file_path == owner))
}
