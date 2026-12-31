use crate::CommentForms;

const C_BLOCK: &[(&str, &str)] = &[("/*", "*/")];
const FORMS: &[(&[&str], &[&str], &[(&str, &str)])] = &[
    (&["python", "ruby", "r", "yaml"], &["#"], &[]),
    (&["properties"], &["#", "!"], &[]),
    (&["nix"], &["#"], C_BLOCK),
    (&["terraform", "php"], &["#", "//"], C_BLOCK),
    (&["lua", "luau"], &["--"], &[("--[[", "]]")]),
    (&["erlang"], &["%"], &[]),
    (&["vbnet"], &["'"], &[]),
    (&["cobol"], &["*>"], &[]),
    (&["pascal"], &["//"], &[("(*", "*)"), ("{", "}")]),
    (&["xml", "vue", "svelte", "astro"], &[], &[("<!--", "-->")]),
    (&["cfml"], &[], &[("<!---", "--->")]),
    (&["cfquery"], &["--"], C_BLOCK),
    (&["twig"], &[], &[("{#", "#}")]),
    (&["liquid"], &[], &[("{% comment %}", "{% endcomment %}")]),
    (&["razor"], &[], &[("@*", "*@")]),
    (
        &[
            "typescript", "javascript", "tsx", "jsx", "arkts", "go", "rust", "java", "c", "cpp",
            "csharp", "swift", "kotlin", "dart", "scala", "objc", "solidity", "cfscript",
        ],
        &["//"],
        C_BLOCK,
    ),
];

impl CommentForms {
    pub fn of(language: &str) -> Option<CommentForms> {
        FORMS.iter().find_map(|&(names, line, blocks)| {
            names.contains(&language).then_some(Self { line, blocks })
        })
    }
}
