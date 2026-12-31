// codechi:test rit
use super::js_binding_encloses_reference::js_binding_encloses_reference;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// 4fdda779 name-matcher.ts:13809-13840: a declaration whose block (or `for` statement) is open at the reference, a
/// parameter list whose body is, or a lone `View =>` whose body is; never a `require(` value, a closed block, a
/// finished arrow or a destructuring's name. Brackets in strings and regex literals open no scope.
#[test]
fn zut_js_binding_encloses_reference_reads_scopes() {
    let rows: [(&str, u32, u32, bool); 11] = [
        ("function render(name) {\n  var View = this.get('view');\n  view = new View(name);\n}", 3, 13, true),
        ("function f() {\n  const View = require('./view');\n  new View();\n}", 3, 6, false),
        ("function f(x) {\n  if (x) { let View = 1; }\n  new View();\n}", 3, 6, false),
        ("function f(View) {\n  new View();\n}", 2, 6, true),
        ("function f(xs) {\n  xs.map(View => new View());\n}", 2, 21, true),
        ("function f(xs) {\n  xs.map(View => 1);\n  new View();\n}", 3, 6, false),
        ("function f() {\n  var View = g('}');\n  new View();\n}", 3, 6, true),
        ("function f(s) {\n  var View = /}/.test(s);\n  new View();\n}", 3, 6, true),
        ("function f(xs) {\n  for (const View of xs) g(View);\n  new View();\n}", 3, 6, false),
        ("function f(xs) {\n  for (const View of xs) {\n    new View();\n  }\n}", 3, 8, true),
        ("function f() {\n  let View, o;\n  new View();\n}", 3, 6, false),
    ];
    for (source, line, column, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("lib/app.js", source);
        let func = node("f", NodeKind::Function, "f", "f", "lib/app.js", Language::Javascript, 1);
        let mut r = uref("f", "View", EdgeKind::Instantiates.into(), "lib/app.js", Language::Javascript, line);
        r.column = column;
        assert_eq!(js_binding_encloses_reference("View", &func, &r, &ctx), expected, "{source:?}");
    }
}
