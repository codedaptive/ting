//! `vb_may_extend`: whether a VB.NET value might reach an extension through a conversion nothing here checks.

use std::sync::LazyLock;

use regex::Regex;

use resolve_vbnet_types::{VbType, is_vb_builtin, vb_type_key};

/// The collection interfaces, and `Array`, an array converts to.
static ARRAY_INTERFACES: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:IEnumerable|IList|ICollection|IReadOnlyList|IReadOnlyCollection|Array)$").ok()
});
/// An interface's name by .NET's convention, matched with case.
static INTERFACE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^I[A-Z]").ok());

/// Whether a value of type `t` might reach an extension declared for `param` through a conversion nothing here can
/// check (fork `mayExtend`, vbnet-receivers.ts:1282-1296): always for an `Object` parameter; between an array and a
/// non-array only an array to a collection interface or `Array`; never to a built-in parameter; from a built-in type
/// only to an `I`-named interface; otherwise `open`, whether an outside base type may lead `t` there.
pub fn vb_may_extend(t: &VbType, open: bool, param: &VbType) -> bool {
    if vb_type_key(param) == "object" {
        return true;
    }
    if param.array != t.array {
        return t.array && ARRAY_INTERFACES.as_ref().is_some_and(|re| re.is_match(&param.name));
    }
    if is_vb_builtin(param) {
        return false;
    }
    if is_vb_builtin(t) {
        return INTERFACE.as_ref().is_some_and(|re| re.is_match(&param.name));
    }
    open
}
