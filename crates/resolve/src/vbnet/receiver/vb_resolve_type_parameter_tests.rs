// codechi:test rit
use super::vb_resolve_type_parameter;
use crate::vbnet::types::VbType;
use crate::vbnet::vb_test_support::vb;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1099-1112: the method's parameters first, then the types around the site; a parameter means
// its constraint (none when it has none); an array, a built-in, a qualified name or an unsited type is itself.
#[test]
fn zut_vb_resolve_type_parameter() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "G.vb",
        "Public Class Repo(Of T As Entity, U)\n    Function Fetch(Of M As Base)() As M\n    End Function\nEnd Class\n",
    );
    let repo = vb("repo", NodeKind::Class, "Repo", "Repo", "G.vb", 1, 4);
    let fetch = vb("fetch", NodeKind::Method, "Fetch", "Repo::Fetch", "G.vb", 2, 3);
    ctx.add_node(repo.clone());
    ctx.add_node(fetch.clone());
    let at = |name: &str| VbType { name: name.into(), file: Some("G.vb".into()), line: Some(2), ..VbType::default() };
    let rows: Vec<(&str, Option<VbType>, Option<&_>, Option<&str>)> = vec![
        ("nothing", None, None, None),
        ("class parameter", Some(at("T")), None, Some("Entity")),
        ("unconstrained", Some(at("U")), None, None),
        ("method parameter", Some(at("M")), Some(&fetch), Some("Base")),
        ("method parameter without the method", Some(at("M")), None, Some("M")),
        ("a class is no method", Some(at("M")), Some(&repo), Some("M")),
        ("plain name", Some(at("Widget")), None, Some("Widget")),
        ("array", Some(VbType { array: true, ..at("T") }), None, Some("T")),
        ("qualified", Some(VbType { qualifier: Some(vec!["x".into()]), ..at("T") }), None, Some("T")),
        ("unsited", Some(VbType { file: None, ..at("T") }), None, Some("T")),
    ];
    for (case, t, owner, expected) in rows {
        let got = vb_resolve_type_parameter(t, owner, &ctx);
        assert_eq!(got.as_ref().map(|t| t.name.as_str()), expected, "{case}");
    }
}
