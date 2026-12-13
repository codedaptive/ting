//! `reason_details`: the plain words of every reason, in this one place.

use crate::{CompletenessReason, ReasonKind};

/// How many names a detail lists before it says how many more there are.
const NAMES_SHOWN: usize = 5;

/// The reason of `kind` with its plain words (SPEC-codegraph-server rules 45 and 46), or `None` when it does not
/// apply: a kind that counts gets `None` for a count of 0, a kind that names gets `None` for no names. `count` and
/// `names` are what the reason applies to; each kind reads the ones its words use and ignores the other.
pub fn reason_details(kind: ReasonKind, count: usize, names: &[&str]) -> Option<CompletenessReason> {
    let counted = count > 0;
    let named = !names.is_empty();
    let s = if count == 1 { "" } else { "s" };
    let detail = match kind {
        ReasonKind::Unresolved if counted && named => {
            format!("{count} unresolved reference{s} named {}", name_list(names))
        }
        ReasonKind::NameOnly if counted => format!("{count} edge{s} bound by name only"),
        ReasonKind::Dynamic if named => format!("dynamic dispatch can reach {}", name_list(names)),
        ReasonKind::NotIndexed if counted => format!("{count} file{s} not in the index"),
        ReasonKind::Stale if counted && named => {
            let verb = if count == 1 { "differs" } else { "differ" };
            format!("{count} file{s} {verb} on disk from the index: {}", name_list(names))
        }
        ReasonKind::CutShort if named => format!("cut short by {}", names[0]),
        ReasonKind::IncompleteIndex if counted => "the index's last build or sync did not finish".to_string(),
        ReasonKind::NotRun if named => format!("query not run: {}", names[0]),
        ReasonKind::DataFiles if counted => count.to_string(),
        _ => return None,
    };
    Some(CompletenessReason { kind, detail })
}

/// The names joined with `, `; past `NAMES_SHOWN`, the first ones then `, +N more`.
fn name_list(names: &[&str]) -> String {
    let shown = names[..names.len().min(NAMES_SHOWN)].join(", ");
    match names.len().saturating_sub(NAMES_SHOWN) {
        0 => shown,
        more => format!("{shown}, +{more} more"),
    }
}
