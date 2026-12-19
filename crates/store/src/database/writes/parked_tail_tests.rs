// codechi:test zit
use super::parked_tail::parked_tail;
use ::shared::{EdgeKind, ReferenceKind};

#[test]
fn flags_only_module_tails() {
    for (name, kind, tail, flag) in [
        ("util.greet", EdgeKind::Calls, "greet", 0),
        ("lazy-import:./pages/Team", EdgeKind::References, "module:Team", 1),
        ("package:app/b.dart", EdgeKind::Imports, "b", 0),
    ] {
        assert_eq!(parked_tail(name, ReferenceKind::Edge(kind)), (tail.into(), flag), "{name}");
    }
}
