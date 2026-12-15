use crate::PinnedOpenerDeps;
use std::path::Path;

/// One pin at an indexed root with a working builder, and an absent sibling.
pub fn pins(deps: &dyn PinnedOpenerDeps, root: &Path, missing: &Path) {
    assert_eq!(deps.list_pinned().unwrap(), [root]);
    assert_eq!(deps.unopenable_reason(missing), Some("directory is gone"));
    assert_eq!(deps.unopenable_reason(root), None);
    assert!(!deps.is_open(root));
    deps.open(root).unwrap();
    assert!(deps.is_open(root));
    assert!(!deps.is_open(missing));
    deps.log("opened pin");
}
