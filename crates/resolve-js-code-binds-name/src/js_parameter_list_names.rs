//! A parameter list that names a name, never a control-flow head (4fdda779 name-matcher.ts:13777-13796): the fork's
//! `jsParameterListPattern(name, '').test(text)`, the pattern read at each `(` by `list_match_end.rs`.

use crate::list_match_end::list_match_end;
use crate::list_scan::ListScan;

/// Whether some parameter list in `text` names `name`. Every `(` shares one scan, so a parameter head from which no
/// walk reaches an end is walked once per call; a head that reaches one is walked again by each walk that comes to it.
pub(crate) fn js_parameter_list_names(text: &str, name: &str) -> bool {
    let mut scan = ListScan::default();
    text.match_indices('(').any(|(open, _)| list_match_end(text, open, name, &mut scan).is_some())
}
