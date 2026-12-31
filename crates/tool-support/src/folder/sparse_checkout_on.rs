use std::path::Path;

use ::ccvcslib::{Vcs, VcsError};

pub(crate) fn sparse_checkout_on(vcs: &(impl Vcs + ?Sized), top: &Path) -> Result<bool, VcsError> {
    if vcs.is_sparse(top)? {
        return Ok(true);
    }
    Ok(vcs
        .config_origin(top, "core.sparseCheckout")?
        .is_some_and(|setting| is_git_true(&setting.value)))
}

fn is_git_true(value: &str) -> bool {
    let value = value.trim();
    ["true", "yes", "on"].iter().any(|word| value.eq_ignore_ascii_case(word))
        || value.parse::<i64>().is_ok_and(|number| number != 0)
}
