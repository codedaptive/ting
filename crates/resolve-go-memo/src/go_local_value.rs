//! `GoLocalValue`: what a Go parameter or local holds, by its declaration.

use crate::go_type_ref::GoTypeRef;

/// The fork's `GoLocalValue` (`src/resolution/name-matcher.ts:26190`), less its `null`, which is `None` where it is
/// read (`go_local_value_of`): the project type the value is written or asserted as, or the directory of the project
/// package its value comes from when a call says so (`None` when none does).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoLocalValue {
    Type(GoTypeRef),
    Origin(Option<String>),
}
