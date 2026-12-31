// codechi:test rit
//! `holder_scope_at`: where a same-file holder is seen from (fork name-matcher.ts:16022-16039, :13694-13709).

use super::holder_scope_at::holder_scope_at;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const SOURCE: &str = "const App = { a() {} };\nfunction f(App) {\n  App.a();\n}\nfunction g() {\n  const Local = { b() {} };\n  Local.b();\n}\nLocal.b();\nApp.a();\n";

fn at(kind: NodeKind, qualified_name: &str, (sl, sc): (u32, u32), (el, ec): (u32, u32)) -> Node {
    let name = qualified_name.rsplit('.').next().unwrap_or(qualified_name);
    let mut n = node(qualified_name, kind, name, qualified_name, "app.js", Language::Javascript, sl);
    (n.end_line, n.start_column, n.end_column) = (el, sc, ec);
    n
}

/// `None`: unseen; `Some(None)`: the whole file; `Some(Some(open))`: the `{` offset of the holder's block (`g`'s, 68).
#[test]
fn zut_holder_scope_at_ranks_by_block_and_respects_local_bindings() {
    let app = at(NodeKind::Constant, "App", (1, 6), (1, 22));
    let local = at(NodeKind::Constant, "Local", (6, 8), (6, 26));
    let utils = at(NodeKind::Variable, "App.utils", (7, 2), (7, 10));
    let mut ctx = context_of(vec![
        at(NodeKind::File, "app.js", (1, 0), (10, 8)),
        at(NodeKind::Function, "f", (2, 0), (4, 1)),
        at(NodeKind::Function, "g", (5, 0), (8, 1)),
        app.clone(),
        local.clone(),
        utils.clone(),
    ]);
    ctx.add_file("app.js", SOURCE);
    for (holder, from, (line, column), expected) in [
        (&app, "f", (3, 2), None),
        (&app, "app.js", (10, 0), Some(None)),
        (&app, "g", (7, 2), Some(None)),
        (&local, "g", (7, 2), Some(Some(68))),
        (&local, "app.js", (9, 0), None),
        (&utils, "app.js", (9, 0), Some(None)),
        (&utils, "f", (3, 2), None),
    ] {
        let mut r = uref(from, "x.y", EdgeKind::Calls.into(), "app.js", Language::Javascript, line);
        r.column = column;
        assert_eq!(holder_scope_at(holder, &r, &ctx), expected, "{} from {from} at {line}:{column}", holder.qualified_name);
    }
}

/// `SOURCE` with `g` renamed `gg`, so `g`'s block opens one byte later (69).
const MOVED: &str = "const App = { a() {} };\nfunction f(App) {\n  App.a();\n}\nfunction gg() {\n  const Local = { b() {} };\n  Local.b();\n}\nLocal.b();\nApp.a();\n";

/// The file's block index is kept between calls: a repeat over the same text gives the cold answer, and a call after
/// the text at the same path changes answers from the new text, then from the old one again.
#[test]
fn zut_holder_scope_at_follows_the_file_text_across_calls() {
    let local = at(NodeKind::Constant, "Local", (6, 8), (6, 26));
    let mut ctx = context_of(vec![
        at(NodeKind::File, "app.js", (1, 0), (10, 8)),
        at(NodeKind::Function, "g", (5, 0), (8, 1)),
        local.clone(),
    ]);
    let mut r = uref("g", "x.y", EdgeKind::Calls.into(), "app.js", Language::Javascript, 7);
    r.column = 2;
    for (row, text, expected) in [
        ("cold", SOURCE, Some(Some(68))),
        ("repeat", SOURCE, Some(Some(68))),
        ("moved", MOVED, Some(Some(69))),
        ("moved repeat", MOVED, Some(Some(69))),
        ("back", SOURCE, Some(Some(68))),
    ] {
        ctx.add_file("app.js", text);
        assert_eq!(holder_scope_at(&local, &r, &ctx), expected, "{row}");
    }
}
