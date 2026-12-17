// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{head_of, PascalMemo};
use ::shared::NodeKind;

const UNIT: &str = "  TFoo = class
  end;
    FBar: TBar;
  end;
  TBar = class
  end;
var
  GBar: TBar;
  GCount: Integer;
";

#[test]
fn zut_head_of() {
    let foo = pnode("foo", NodeKind::Class, "TFoo", "TFoo", "u.pas", 1);
    let ctx = project(
        &[("u.pas", UNIT), ("utils.pas", "")],
        vec![
            foo.clone(),
            pnode("fbar", NodeKind::Field, "FBar", "TFoo::FBar", "u.pas", 3),
            pnode("bar", NodeKind::Class, "TBar", "TBar", "u.pas", 5),
            pnode("gbar", NodeKind::Variable, "GBar", "GBar", "u.pas", 8),
            pnode("gcount", NodeKind::Variable, "GCount", "GCount", "u.pas", 9),
            pnode("utils", NodeKind::Module, "Utils", "Utils", "utils.pas", 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        (Some(&foo), ":TBar", Some((Some("bar"), false, None))),
        (Some(&foo), ":TNope", Some((None, false, None))),
        (Some(&foo), "Self", Some((Some("foo"), false, None))),
        (None, "self", None),
        (Some(&foo), "fbar", Some((Some("bar"), false, None))),
        (Some(&foo), "TBar", Some((Some("bar"), true, None))),
        (None, "GBar", Some((Some("bar"), false, None))),
        (None, "GCount", Some((None, false, None))),
        (None, "Utils", Some((None, false, Some("utils.pas")))),
        (None, "Nothing", None),
    ];
    for (cls, name, expected) in rows {
        let head = head_of(name, cls, &pref("caller", "u.pas", 12), &ctx, &memo);
        let head = head.map(|h| (h.type_node.map(|t| t.id), h.class_ref, h.unit_file));
        let expected = expected.map(|(t, c, u): (Option<&str>, bool, Option<&str>)| {
            (t.map(str::to_string), c, u.map(str::to_string))
        });
        assert_eq!(head, expected, "{name}");
    }
}
