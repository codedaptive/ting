// codechi:test zit
use super::assign_ids::assign_ids;
use crate::grep::result::GrepGroup;
use crate::grep::result::GrepSymbolRef;

fn group(id: Option<&str>) -> GrepGroup {
    GrepGroup {
        symbol: id.map(|id| GrepSymbolRef {
            id: id.into(),
            name: "f".into(),
            kind: "function".into(),
            path: "a.rs".into(),
            span: "L1-L2".into(),
        }),
        path: "a.rs".into(),
        in_degree: 0,
        hits: vec![],
        questionable_in_degree: None,
        stale: false,
    }
}

#[test]
fn duplicates_are_suffixed_in_output_order_and_null_symbols_are_ignored() {
    let mut groups = [
        group(Some("a.rs#f")),
        group(None),
        group(Some("b.rs#f")),
        group(Some("a.rs#f")),
        group(Some("a.rs#f")),
    ];
    assign_ids(&mut groups);
    let ids: Vec<_> = groups
        .iter()
        .map(|g| g.symbol.as_ref().map(|s| s.id.as_str()))
        .collect();
    assert_eq!(
        ids,
        [
            Some("a.rs#f"),
            None,
            Some("b.rs#f"),
            Some("a.rs#f~2"),
            Some("a.rs#f~3")
        ]
    );
}
