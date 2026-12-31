// codechi:test zit
use super::headline::headline;
use crate::blast::{AreaTests, OutsideFocus};
use crate::test_support::{area, hit, module, report};

#[test]
fn dependents_say_how_many_areas_can_be_affected() {
    let mut r = report();
    r.depth = Some(2);
    r.areas = vec![area("a", AreaTests::Na), area("b", AreaTests::Na)];
    r.modules = vec![module(
        "m",
        vec![hit("x", "m/x.rs"), hit("y", "m/y.rs"), hit("z", "m/z.rs")],
    )];
    assert_eq!(
        headline(&r, 3),
        "**2 areas changed → 1 area can be affected.** 3 dependent symbols, depth 2."
    );
}

#[test]
fn no_dependents_say_nothing_depends_on_it() {
    let mut r = report();
    r.areas = vec![area("a", AreaTests::Na)];
    assert_eq!(
        headline(&r, 0),
        "**Nothing outside this diff depends on it.** 1 area changed; no indexed dependents at full closure."
    );
}

#[test]
fn dependents_only_outside_the_focus_name_the_focus() {
    let mut r = report();
    r.outside_focus = Some(OutsideFocus {
        dirs: "src, lib".into(),
        count: 1,
        modules: vec![],
    });
    assert_eq!(
        headline(&r, 0),
        "**Nothing inside this session's focus (src, lib) depends on it.** 0 areas changed; 1 dependent symbol outside it, listed under Outside focus."
    );
}
