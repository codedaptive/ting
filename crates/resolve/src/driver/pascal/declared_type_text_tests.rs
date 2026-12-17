// codechi:test zit
use super::declared_type_text;
use super::pascal_fixture::{pnode, project};
use ::shared::NodeKind;

const DECLS: &str = "  FFoo: TFoo; // the foo
  FOnLoad,
  FOnSave: TSaveEvent;
  property OnClick;
  property Items[Index: Integer]: TItem read GetItem;
  Count := 1;
  FA, FB: Integer;
  SuperFA: Boolean; FA: Word;
";

#[test]
fn zut_declared_type_text() {
    let ctx = project(&[("u.pas", DECLS)], vec![]);
    let rows = [
        (NodeKind::Field, "FFoo", 1, "TFoo;"),
        (NodeKind::Field, "FOnLoad", 2, "TSaveEvent;"),
        (NodeKind::Field, "FOnSave", 3, "TSaveEvent;"),
        (NodeKind::Property, "OnClick", 4, ""),
        (NodeKind::Property, "Items", 5, "TItem read GetItem;"),
        (NodeKind::Variable, "Count", 6, ""),
        (NodeKind::Field, "FA", 7, "Integer;"),
        (NodeKind::Field, "FB", 7, "Integer;"),
        (NodeKind::Field, "FA", 8, "Word;"),
    ];
    for (kind, name, line, expected) in rows {
        let decl = pnode(name, kind, name, name, "u.pas", line);
        assert_eq!(declared_type_text(&decl, &ctx), expected, "{name} at {line}");
    }
}
