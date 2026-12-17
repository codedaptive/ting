// codechi:test rit
//! `this_member_fn_ref`: a `this.<name>` function value resolves to a same-file function or method of the enclosing
//! scope, the earliest by position, at 0.95.

use super::this_member_fn_ref::this_member_fn_ref;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

const TS: Language = Language::Typescript;
const FILE: &str = "src/panel.ts";

#[test]
fn zut_this_member_fn_ref() {
    let vue = "src/ItemView.vue";
    let rows = [
        (
            "B1 empty member",
            vec![
                node("panel", NodeKind::Class, "Panel", "Panel", FILE, TS, 1),
                node("blank", NodeKind::Method, "", "Panel::", FILE, TS, 4),
            ],
            "panel",
            "this.",
            FILE,
            None,
        ),
        (
            "B2 from node missing",
            vec![node("click", NodeKind::Method, "onClick", "Panel::onClick", FILE, TS, 4)],
            "gone",
            "this.onClick",
            FILE,
            None,
        ),
        (
            "B3 Vue member is its own scope",
            vec![
                node("fetch", NodeKind::Method, "fetchComments", "ItemView::fetchComments", vue, Language::Vue, 30),
                node("item", NodeKind::Method, "item", "ItemView::item", vue, Language::Vue, 12),
            ],
            "fetch",
            "this.item",
            vue,
            Some("item"),
        ),
        (
            "B4a class from node is the scope",
            vec![
                node("panel", NodeKind::Class, "Panel", "Panel", FILE, TS, 1),
                node("click", NodeKind::Method, "onClick", "Panel::onClick", FILE, TS, 4),
            ],
            "panel",
            "this.onClick",
            FILE,
            Some("click"),
        ),
        (
            "B4b top-level from node has no scope",
            vec![
                node("run", NodeKind::Function, "run", "run", FILE, TS, 1),
                node("click", NodeKind::Method, "onClick", "Panel::onClick", FILE, TS, 4),
            ],
            "run",
            "this.onClick",
            FILE,
            None,
        ),
        (
            "B5a a property is not taken",
            vec![
                node("render", NodeKind::Method, "render", "Panel::render", FILE, TS, 8),
                node("label", NodeKind::Property, "label", "Panel::label", FILE, TS, 2),
            ],
            "render",
            "this.label",
            FILE,
            None,
        ),
        (
            "B5b another file's member is not taken",
            vec![
                node("render", NodeKind::Method, "render", "Panel::render", FILE, TS, 8),
                node("click", NodeKind::Method, "onClick", "Panel::onClick", "src/other.ts", TS, 4),
            ],
            "render",
            "this.onClick",
            FILE,
            None,
        ),
        (
            "B5c the from node itself is not taken",
            vec![node("click", NodeKind::Method, "onClick", "Panel::onClick", FILE, TS, 4)],
            "click",
            "this.onClick",
            FILE,
            None,
        ),
        (
            "B6 a member only on a supertype gives None",
            vec![
                node("panel", NodeKind::Class, "Panel", "Panel", FILE, TS, 1),
                node("base", NodeKind::Class, "Base", "Base", FILE, TS, 18),
                node("render", NodeKind::Method, "render", "Panel::render", FILE, TS, 8),
                node("save", NodeKind::Method, "save", "Base::save", FILE, TS, 20),
            ],
            "render",
            "this.save",
            FILE,
            None,
        ),
        (
            "B7 the earliest by position wins",
            vec![
                node("render", NodeKind::Method, "render", "Panel::render", FILE, TS, 20),
                node("late", NodeKind::Method, "onClick", "Panel::onClick", FILE, TS, 9),
                node("early", NodeKind::Method, "onClick", "Panel::onClick", FILE, TS, 4),
            ],
            "render",
            "this.onClick",
            FILE,
            Some("early"),
        ),
    ];
    let mut wrong = Vec::new();
    for (label, nodes, from, name, file, want) in rows {
        let language = if file == vue { Language::Vue } else { TS };
        let r = uref(from, name, ReferenceKind::FunctionRef, file, language, 40);
        let ctx = context_of(nodes);
        // Every context records `Panel` extends `Base`; only the B6 row holds both nodes.
        ctx.record_supertype("panel", "base");
        let got = this_member_fn_ref(&r, &ctx)
            .map(|m| (m.target_node_id, m.confidence, m.resolved_by));
        let want = want.map(|id: &str| (id.to_string(), 0.95, ResolvedBy::FunctionRef));
        if got != want {
            wrong.push(format!("{label}: got {got:?}, want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
