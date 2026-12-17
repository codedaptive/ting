// codechi:test rit
use super::is_import_shadowed_by_js_binding::is_import_shadowed_by_js_binding;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

const HEAD: &str = "var View = require('./view');\nvar app = module.exports = {};\napp.render = function render";

/// Fork name-matcher.ts:13927-13938 on express's `app.render` (lib/application.js:18, 522-552): the import of `View`
/// is shadowed where `render` binds `View` in a scope open at the reference (a `var`, a parameter, a lone arrow
/// parameter still open), and kept for a `require(` local, a block closed before the reference, a call written on a
/// receiver, or an interface target. A call's column is where its expression starts (`this` in `this.View(…)`),
/// as the fork's bareCallReceiver reads it (:4325-4345).
#[test]
fn zut_is_import_shadowed_by_js_binding_reads_the_calling_function() {
    let rows: [(&str, EdgeKind, u32, NodeKind, bool); 7] = [
        ("(name) {\n  var View = this.get('view');\n  view = new View(name);\n};", EdgeKind::Instantiates, 13, NodeKind::Class, true),
        ("(name) {\n  const View = require('./view');\n  view = new View(name);\n};", EdgeKind::Instantiates, 13, NodeKind::Class, false),
        ("(name) {\n  if (name) { let View = 1; }\n  view = new View(name);\n};", EdgeKind::Instantiates, 13, NodeKind::Class, false),
        ("(View) {\n  var x = 1;\n  view = new View(name);\n};", EdgeKind::Instantiates, 13, NodeKind::Class, true),
        ("(name) {\n  var x = 1;\n  [1].map(View => new View(name));\n};", EdgeKind::Instantiates, 22, NodeKind::Class, true),
        ("(name) {\n  var View = this.get('view');\n  this.View(name);\n};", EdgeKind::Calls, 2, NodeKind::Function, false),
        ("(name) {\n  var View = this.get('view');\n  view = new View(name);\n};", EdgeKind::Instantiates, 13, NodeKind::Interface, false),
    ];
    for (body, kind, column, target_kind, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("lib/application.js", &format!("{HEAD}{body}"));
        let mut render = node("render", NodeKind::Function, "render", "render", "lib/application.js", Language::Javascript, 3);
        render.end_line = 6;
        ctx.add_node(render);
        ctx.add_node(node("view", target_kind, "View", "View", "lib/view.js", Language::Javascript, 52));
        let mut r = uref("render", "View", kind.into(), "lib/application.js", Language::Javascript, 5);
        r.column = column;
        let found = ResolvedRef::new(&r, "view", 0.9, ResolvedBy::Import);
        let shadowed = is_import_shadowed_by_js_binding(&found, &r, &ctx, &ExactNameMemo::default());
        assert_eq!(shadowed, expected, "{body:?}");
    }
}
