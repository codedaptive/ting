//! The export readers that work on a file's text alone, with no resolution context, reached through the crate's
//! public surface: `local_export_aliases` (fork `extractLocalExportAliases`) and `default_export_binding`
//! (fork `defaultExportBinding`).

use ::resolve_base_exports::default_export_binding;
use ::resolve_base_exports::local_export_aliases;

pub(crate) const CASES: &[crate::Case] = &[
    ("local_export_aliases_pairs_each_exported_name_with_its_local_name", || {
        let content = "function realImpl() {}\nexport { realImpl as alias };\nmodule.exports = { parse, format: formatDate };\n";
        let pairs = local_export_aliases(content);
        assert_eq!(
            pairs,
            [
                ("alias".to_string(), "realImpl".to_string()),
                ("parse".to_string(), "parse".to_string()),
                ("format".to_string(), "formatDate".to_string()),
            ]
        );
    }),
    ("default_export_binding_reads_the_statement_or_the_default_alias", || {
        assert_eq!(
            default_export_binding("const Page = 1;\nexport default Page;\n").as_deref(),
            Some("Page")
        );
        assert_eq!(
            default_export_binding("export { Page as default };\n").as_deref(),
            Some("Page")
        );
        assert_eq!(
            default_export_binding("export default withAuth(Page);\n"),
            None
        );
    }),
];
