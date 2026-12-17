// codechi:test zut
//! `default_export_binding`: the binding a module's default export is as a whole. Cases from the fork's docstring
//! (alias-binding.ts) and the default-export fixtures of expo-router, ambient-module-imports and import-default-as.

use super::default_export_binding::default_export_binding;

fn binding(content: &str) -> Option<String> {
    default_export_binding(content)
}

#[test]
fn an_export_default_statement_naming_a_binding_is_that_binding() {
    assert_eq!(
        binding("function Home() {}\nexport default Home;"),
        Some("Home".into())
    );
    assert_eq!(
        binding("function Home() {}\nexport default Home"),
        Some("Home".into())
    );
    assert_eq!(
        binding("const Card = () => null;\nexport default Card;\n"),
        Some("Card".into())
    );
    assert_eq!(
        binding("  export default   $store ;\n"),
        Some("$store".into())
    );
}

#[test]
fn a_statement_after_a_semicolon_on_the_same_line_counts() {
    assert_eq!(
        binding("declare module 'd' { const tool: Tool; export default tool; }"),
        Some("tool".into())
    );
}

#[test]
fn a_local_name_exported_as_default_is_the_binding() {
    assert_eq!(binding("export { Home as default };"), Some("Home".into()));
    assert_eq!(binding("export { Home as default }\n"), Some("Home".into()));
    assert_eq!(
        binding("function a() {}\nexport { a, b as default };\n"),
        Some("b".into())
    );
    assert_eq!(binding("exports.default = Page;\n"), Some("Page".into()));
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
