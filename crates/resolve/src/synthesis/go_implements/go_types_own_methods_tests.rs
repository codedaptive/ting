// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1160-1184 (`ownMethods`).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::go_implements_fixture_tests::Go;
use ::shared::NodeKind;

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_own_methods() {
        let go = Go::default().ty("S", NodeKind::Struct, "pkg/s.go", 1, &[("Get", "(a int)"), ("get", "()")]);
        go.with_types(|types| {
            let own = types.own_methods("S");
            assert_eq!(own.names, HashSet::from(["Get".to_string(), "pkg\0get".to_string()]));
            let signatures = HashMap::from([
                ("Get".to_string(), vec![Some("(a int)".to_string())]),
                ("pkg\0get".to_string(), vec![Some("()".to_string())]),
            ]);
            assert_eq!(own.signatures, signatures);
            assert!(Rc::ptr_eq(&own, &types.own_methods("S")));
            assert!(types.own_methods("none").names.is_empty());
        });
    }
}
