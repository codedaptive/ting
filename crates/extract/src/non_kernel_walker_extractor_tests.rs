// codechi:test zut
use crate::non_kernel_walker_extractor::non_kernel_walker_extractor;
use ::shared::Language as L;

#[test]
fn non_kernel_walker_extractor_picks_the_walker_by_language_path_and_content() {
    // (language, path, content, the language the chosen extractor walks; None: no extractor)
    let rows: &[(L, &str, &str, Option<L>)] = &[
        (L::Arkts, "a.ets", "let x = 1;\n", Some(L::Arkts)),
        (L::Cobol, "a.cbl", "PROGRAM-ID. A.\n", Some(L::Cobol)),
        (L::Erlang, "a.erl", "-module(a).\n", Some(L::Erlang)),
        (L::Nix, "a.nix", "{ }\n", Some(L::Nix)),
        (L::Pascal, "a.pas", "unit A;\n", Some(L::Pascal)),
        (L::Pascal, "a.dfm", "object F: TF\nend\n", None),
        (L::Pascal, "a.FMX", "object F: TF\nend\n", None),
        (L::Solidity, "a.sol", "contract A {}\n", Some(L::Solidity)),
        (L::Terraform, "a.tf", "variable \"a\" {}\n", Some(L::Terraform)),
        (L::Vbnet, "a.vb", "Module A\nEnd Module\n", Some(L::Vbnet)),
        (L::Objc, "a.m", "@interface A\n@end\n", Some(L::Objc)),
        (L::Cfquery, "a.cfm", "SELECT 1\n", Some(L::Cfquery)),
        (L::Cfml, "a.cfc", "<cfcomponent></cfcomponent>", None),
        // Bare-script CFML is walked by the cfscript extractor.
        (L::Cfml, "a.cfc", "component {}\n", Some(L::Cfscript)),
        (L::Cfscript, "a.cfm", "<cfset x = 1>", None),
        (L::Cfscript, "a.cfs", "function f() {}\n", Some(L::Cfscript)),
        (L::Python, "a.py", "x = 1\n", None),
        (L::Svelte, "a.svelte", "<div></div>\n", None),
        (L::Yaml, "a.yaml", "a: 1\n", None),
    ];
    for (language, path, content, expected) in rows {
        let walked = non_kernel_walker_extractor(*language, path, content).map(|e| e.language());
        assert_eq!(walked, *expected, "row {language:?} {path} {content:?}");
    }
}
