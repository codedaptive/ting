//! `vb_unalias`: a VB.NET type with its import alias spelled out.

use resolve_base_model::context::ResolutionContext;

use crate::vb_import_aliases::vb_import_aliases;
use resolve_vbnet_types::VbType;

/// `t` with an import alias of `file` it is written with spelled out: a bare name that is an alias takes the target's
/// name and qualifier; a first qualifier that is an alias becomes the target's qualifier and lowercased name (fork
/// `unalias`, vbnet-receivers.ts:725-735).
pub(crate) fn vb_unalias(t: &VbType, file: &str, ctx: &dyn ResolutionContext) -> VbType {
    let aliases = vb_import_aliases(file, ctx);
    let Some(qualifier) = &t.qualifier else {
        return match aliases.get(&t.name.to_lowercase()) {
            Some(target) => VbType { name: target.name.clone(), qualifier: target.qualifier.clone(), ..t.clone() },
            None => t.clone(),
        };
    };
    let Some(target) = qualifier.first().and_then(|head| aliases.get(head)) else {
        return t.clone();
    };
    let mut spelled = target.qualifier.clone().unwrap_or_default();
    spelled.push(target.name.to_lowercase());
    spelled.extend(qualifier[1..].iter().cloned());
    VbType { qualifier: Some(spelled), ..t.clone() }
}
