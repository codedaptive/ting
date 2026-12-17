// codechi:test rit
//! Tests for implementation_of: which rule held, each row its own test.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{edge, node, FakeStore};
use super::implementation_kind::Implementation;
use super::implementation_of::implementation_of;
use super::run_state::RunState;
use super::OrphanNode;
use std::collections::HashMap;

/// The verdict for a method `name` held by `container`, with `container`'s uses, its conformance to `base` (which
/// holds `run`), and its failed `implements` reference `std::fmt::Display`.
fn verdict(name: &str, container: OrphanNode, used: bool) -> Implementation {
    let mut store = FakeStore::default();
    store.nodes.push(node("base", "Base", "interface", "b.rs", 1, 3, "rust"));
    store.conformances.insert("c".into(), vec!["base".into()]);
    store.members.insert("base".into(), ["run".to_string()].into_iter().collect());
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    st.containing.insert("m".into(), vec![container]);
    if used {
        st.uses.insert("c".into(), vec![edge("caller", "c", "z.rs", "a.rs", "references", 1, 1)]);
    }
    let external = HashMap::from([("c".into(), vec!["std::fmt::Display".into()])]);
    let method = node("m", name, "method", "a.rs", 2, 2, "rust");
    implementation_of(&mut st, &method, &external).unwrap()
}

macro_rules! rows {
    ($(($test:ident, $name:expr, $kind:expr, $used:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $test() {
            let container = node("c", "Thing", $kind, "a.rs", 1, 5, "rust");
            assert_eq!(verdict($name, container, $used), $expected);
        })+
    };
}

rows!(
    (zut_implementation_requirement, "work", "trait", true,
        Implementation::Requirement(node("c", "Thing", "trait", "a.rs", 1, 5, "rust"))),
    (zut_implementation_indexed, "run", "struct", false, Implementation::Indexed),
    (zut_implementation_external, "fmt", "struct", false, Implementation::External),
    (zut_implementation_unproven, "work", "struct", false, Implementation::Unproven(Some(vec!["Display".into()]))),
);
