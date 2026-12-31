// codechi:test rit
use super::pascal_fixture::{ids, pnode, project};
use super::{ancestors_of, PascalMemo};
use ::shared::NodeKind;

const TYPES: &str = "  TC = class(TB)
  TB = class(TA)
  TA = class(TC)
  TD = class(TMissing)
";

#[test]
fn zut_ancestors_of() {
    let tc = pnode("tc", NodeKind::Class, "TC", "TC", "u.pas", 1);
    let td = pnode("td", NodeKind::Class, "TD", "TD", "u.pas", 4);
    let ctx = project(
        &[("u.pas", TYPES)],
        vec![
            tc.clone(),
            pnode("tb", NodeKind::Class, "TB", "TB", "u.pas", 2),
            pnode("ta", NodeKind::Class, "TA", "TA", "u.pas", 3),
            td.clone(),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [(tc, vec!["tc", "tb", "ta"]), (td, vec!["td"])];
    for (cls, expected) in rows {
        assert_eq!(ids(ancestors_of(&cls, &ctx, &memo).iter()), expected, "{}", cls.id);
    }
}
