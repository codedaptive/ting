// codechi:test rit
use super::go_embedded_types;
use super::go_types_fixture::go_project;
use crate::driver::go::GoMemo;
use ::resolve_base::context::ResolutionContext;

#[test]
fn lists_the_project_types_a_declaration_embeds() {
    // Fork name-matcher.ts:25990-26028.
    let (ctx, go) = (go_project(), GoMemo::default());
    let rows: [(&str, &[(&str, &str)]); 3] = [
        ("manager", &[("Base", "store"), ("Item", "model")]),
        ("base", &[("Item", "model")]),
        ("other_manager", &[]),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(id, want)| {
            let node = ctx.get_node_by_id(id).expect(id);
            let got: Vec<(String, String)> =
                go_embedded_types(&node, &ctx, &go).iter().map(|t| (t.name.clone(), t.dir.clone())).collect();
            let want: Vec<(String, String)> = want.iter().map(|(n, d)| (n.to_string(), d.to_string())).collect();
            (got != want).then(|| format!("{id}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
