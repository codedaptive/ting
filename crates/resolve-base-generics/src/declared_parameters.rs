//! `DeclaredParameters`: the parameters a declaration declares.

use std::collections::BTreeMap;

/// The parameters a declaration declares, each with the default a C++ `template <typename P = D>` head gives it.
pub(super) type DeclaredParameters = BTreeMap<String, Option<String>>;
