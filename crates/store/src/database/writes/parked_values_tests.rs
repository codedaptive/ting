// codechi:test rit
use std::collections::BTreeMap;

use ::shared::{EdgeKind, ReferenceKind};
use persistence_kit::TypedValue::{Int, Text};

use crate::database::writes::parked_values::parked_values;

#[test]
fn module_tail_parks_as_module() {
    assert_eq!(
        parked_values("lazy-import:./pages/Team", ReferenceKind::Edge(EdgeKind::References)),
        BTreeMap::from([
            ("status".to_string(), Text("failed".into())),
            ("name_tail".to_string(), Text("module:Team".into())),
            ("module_parked".to_string(), Int(1)),
        ])
    );
}

#[test]
fn plain_tail_parks_as_non_module() {
    assert_eq!(
        parked_values("util.greet", ReferenceKind::Edge(EdgeKind::Calls)),
        BTreeMap::from([
            ("status".to_string(), Text("failed".into())),
            ("name_tail".to_string(), Text("greet".into())),
            ("module_parked".to_string(), Int(0)),
        ])
    );
}
