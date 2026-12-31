// codechi:test zut
use super::has_const_alias_shape;

#[test]
fn zut_a_js_declaration_that_opens_like_an_alias() {
    // 4fdda779 const-alias-synthesizer.ts:232-240: JS_FILE on the path, ALIAS_SHAPE on a line of the content
    let rows = [
        ("a.ts", "export const extname = isWin ? win32.extname : posix.extname;", true),
        ("a.js", "const lexer = _Lexer.lex", true),
        ("a.mjs", "let x = (a.b)", true),
        ("a.cts", "var $ = dom.$;", true),
        ("a.tsx", "export const parse = marked;", true),
        ("a.jsx", "export const parse = marked;", true),
        ("a.ts", "function f() {\n    const h = obj.handler;\n}", true),
        ("a.ts", "const x =\n  a.b;", true),
        ("a.ts", "const x = make(1);", false),
        ("a.ts", "const x = { a };", false),
        ("a.ts", "const x = \"a\";", false),
        ("a.py", "export const parse = marked;", false),
    ];
    for (path, content, shaped) in rows {
        assert_eq!(has_const_alias_shape(path, content), shaped, "{path} {content:?}");
    }
}
