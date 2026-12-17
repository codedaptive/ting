// codechi:test zut
//! `esm_export_list`: the names an ES module's export lists carry.

use super::esm_export_list::esm_export_list;

const IMPORT: &str = "import a from 'b';\n";

/// Fork name-matcher.ts:2169-2189: each export-list form, and no list for a file that is no ES module.
#[test]
fn export_lists() {
    // (label, file text, the names exported, or None for no ES module)
    let rows: [(&str, String, Option<&[&str]>); 8] = [
        ("`export { a, b as c }` keeps local names", "export { a, b as c };\n".into(), Some(&["a", "b"])),
        ("`export type { T }` drops `type`", "export type { T };\n".into(), Some(&["T"])),
        ("`export default x`", "export default x;\n".into(), Some(&["x"])),
        ("`export = x`", format!("{IMPORT}export = x;\n"), Some(&["x"])),
        ("`export default { a, b: c }` shorthand and value", "export default { a, b: c };\n".into(), Some(&["a", "c"])),
        ("`return { a }` shorthand", format!("{IMPORT}function use() {{ return {{ a }} }}\n"), Some(&["a"])),
        ("a classic script", "function f() { return { a } }\n".into(), None),
        ("a CommonJS file", format!("{IMPORT}module.exports = x;\n"), None),
    ];
    for (label, text, expected) in rows {
        let mut names = esm_export_list(&text).map(|set| set.into_iter().collect::<Vec<_>>());
        if let Some(list) = names.as_mut() {
            list.sort();
        }
        let expected = expected.map(|list| list.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>());
        assert_eq!(names, expected, "{label}");
    }
}
