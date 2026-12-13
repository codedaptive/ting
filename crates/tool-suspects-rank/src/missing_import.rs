//! `missing_import`: whether a call crosses into another module its file does not import (fork `missingImport`).

use super::{module_of, CandidateRow, FactsCache};

/// Abstains (false) when caller and target languages differ, when either module is unknown, or when both are the same
/// module. Swift: flags unless an import's name before its first `.` is the target module's name (`import X`,
/// `import struct X.Y`). Rust: a reference written `<crate>::...` names the crate; otherwise flags unless an import is
/// exactly the crate name.
pub(crate) fn missing_import(row: &CandidateRow, cache: &mut FactsCache) -> bool {
    if row.caller_language != row.target_language {
        return false;
    }
    let language = row.target_language.as_str();
    let from = module_of(language, &row.caller_file, &cache.members);
    let to = module_of(language, &row.target_file, &cache.members);
    let (Some(from), Some(to)) = (from, to) else {
        return false;
    };
    if from.id == to.id {
        return false;
    }
    let imports = cache.imports(&row.caller_file);
    if language == "swift" {
        return !imports.iter().any(|name| name.split('.').next() == Some(to.name.as_str()));
    }
    let qualified = row.ref_name.as_deref().and_then(|r| r.strip_prefix(to.name.as_str()));
    if qualified.is_some_and(|rest| rest.starts_with("::")) {
        return false;
    }
    !imports.contains(&to.name)
}
