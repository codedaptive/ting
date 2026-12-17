// codechi:test zit
use std::collections::BTreeSet;

use super::record_use::record_use;
use super::rust_uses::RustUses;

#[test]
fn a_project_use_binds_its_leaves_and_paths() {
    let mut uses = RustUses::default();
    record_use(&mut uses, "crate::util::{take as consume, *}", 4, true, None, &BTreeSet::new());
    assert!(uses.bound.contains("consume") && uses.bound.contains("take"));
    assert_eq!(uses.bound_from["consume"].iter().collect::<Vec<_>>(), ["crate"]);
    let path = &uses.paths["consume"][0];
    assert_eq!((path.segs.join("::"), path.at, path.is_pub), ("crate::util::take".to_string(), 4, true));
    assert_eq!(uses.glob_paths[0].segs, ["crate", "util"]);
    assert!(uses.globs.contains("util") && uses.names.contains("util"));
}

#[test]
fn a_std_or_dependency_use_binds_external_names() {
    let mut uses = RustUses::default();
    let deps = BTreeSet::from(["futures".to_string()]);
    record_use(&mut uses, "std::task::{Context, Poll}", 0, false, None, &deps);
    record_use(&mut uses, "futures::Stream", 9, false, None, &deps);
    assert_eq!(uses.std_paths["Poll"][0].segs, ["std", "task", "Poll"]);
    assert_eq!(uses.paths["Stream"][0].segs, ["futures", "Stream"]);
    let external: Vec<&str> = uses.external.iter().map(|s| s.as_str()).collect();
    assert_eq!(external, ["Context", "Poll", "Stream"]);
    assert!(uses.bound.is_empty() && uses.names.is_empty());
}
