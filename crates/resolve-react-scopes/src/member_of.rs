//! `member_of`: a property of a loader value (4fdda779 frameworks/react.ts:1875-1881).

use crate::loaded::Loaded;
use crate::scopes::Scopes;
use resolve_react_bindings::object_entries;
use crate::value_of::value_of;

/// An export of a module, or what an object literal holds under `key`, read in the object's scope; `None` for
/// anything else.
pub(crate) fn member_of(value: Option<Loaded>, key: &str, scopes: &mut Scopes) -> Option<Loaded> {
    match value? {
        Loaded::Module { spec } => Some(Loaded::Export {
            spec,
            name: key.to_string(),
        }),
        Loaded::Object { text, scope } => {
            let entries = object_entries(&text);
            let held = entries.props.get(key)?;
            value_of(held, scope, scopes)
        }
        _ => None,
    }
}
