//! `loaded_page`: the page a lazy wrapper's loader resolves to (4fdda779 frameworks/react.ts:819-830).

use resolve_react_scopes::Loaded;
use crate::loaded_page_type::LoadedPage;
use resolve_react_bindings::object_entries;
use resolve_react_scopes::Scopes;
use resolve_react_scopes::value_of;

/// A module's default export, an export the loader picks, or the `default` of the object `React.lazy` wants (`{
/// default: m.Chart }`); `None` for anything else.
pub(crate) fn loaded_page(value: Option<Loaded>, scopes: &mut Scopes) -> Option<LoadedPage> {
    match value? {
        Loaded::Module { spec } => Some(LoadedPage {
            spec,
            member: "default".to_string(),
        }),
        Loaded::Export { spec, name } => Some(LoadedPage { spec, member: name }),
        Loaded::Object { text, scope } => {
            let entries = object_entries(&text);
            let inner = entries.props.get("default")?;
            let value = value_of(inner, scope, scopes);
            loaded_page(value, scopes)
        }
        _ => None,
    }
}
