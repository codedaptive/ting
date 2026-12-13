//! `default_export_binding`: the binding a module's default export is as a whole. Cases from the fork's docstring
//! (alias-binding.ts) and the default-export fixtures of expo-router, ambient-module-imports and import-default-as.

use resolve_base_exports::default_export_binding;

fn binding(content: &str) -> Option<String> {
    default_export_binding(content)
}

#[test]
fn a_statement_after_a_semicolon_on_the_same_line_counts() {
    assert_eq!(
        binding("declare module 'd' { const tool: Tool; export default tool; }"),
        Some("tool".into())
    );
}

#[test]
fn the_statement_wins_over_a_default_alias() {
    assert_eq!(
        binding("export { A as default };\nexport default B;\n"),
        Some("B".into())
    );
}

#[test]
fn a_declaration_an_expression_or_a_re_export_is_no_binding() {
    assert_eq!(binding("export default function ObjectDetail() {}"), None);
    assert_eq!(
        binding("export default class Legacy extends React.Component {}"),
        None
    );
    assert_eq!(binding("export default withAuth(Page)"), None);
    assert_eq!(binding("export default React.memo(Home);"), None);
    assert_eq!(binding("export default () => null"), None);
    assert_eq!(binding("export { Home as default } from './Home';\n"), None);
    assert_eq!(binding("const x = 1;\n"), None);
    assert_eq!(binding(""), None);
}

#[test]
fn a_clause_with_no_semicolon_or_newline_after_it_is_not_read() {
    // The fork's clause pattern needs `;` or a newline after `}` (`local_export_aliases` keeps it).
    assert_eq!(binding("export { Home as default }"), None);
}

#[test]
fn text_before_the_statement_on_its_line_hides_it() {
    assert_eq!(binding("const s = 'export default Home;';\n"), None);
}
