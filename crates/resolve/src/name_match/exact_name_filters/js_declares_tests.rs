// codechi:test zut
use super::js_declares::js_declares;

/// Fork name-matcher.ts:14021,14045-14048,14140-14148: a `const`/`let`/`var` of `x`, or a destructuring holding it,
/// declares it unless its value is a `require(`/`import(`; the search resumes past an import's declaration. A later
/// declarator of a list (`let a, x`) and a longer name do not count.
#[test]
fn zut_js_declares_reads_declarations() {
    let rows: [(&str, bool); 9] = [
        ("let x", true),
        ("const [a, x] = pair;", true),
        ("const {\n  x,\n} = obj;", true),
        ("const { x } = require('./m'); let x = 2;", true),
        ("const x = await import('./m');", false),
        ("var x = require ('./m');", false),
        ("let a, x = 2;", false),
        ("const xy = 1; const { ax } = o;", false),
        ("constx = 1;", false),
    ];
    for (source, expected) in rows {
        assert_eq!(js_declares(source, "x"), expected, "{source}");
    }
}
