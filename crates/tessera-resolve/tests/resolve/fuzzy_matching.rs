//! The fork's expected answers for the fuzzy last resort, through the whole pipeline. Fuzzy matching runs for Swift,
//! Objective-C, Rust, CFML, CFScript, CFQuery, Lua, Luau and COBOL. The TypeScript and Java cases pin the fork's
//! answer for languages that do not reach fuzzy yet. `match_fuzzy`'s direct cases are its unit tests.
//!
//! Not ported: fuzzy-case-sensitivity's two PHP cases. A call written in another case than the function
//! (`formatprice(10)` for `FormatPrice`) needs fuzzy matching to admit PHP and PHP's fuzzy filters, both with
//! resolve-php; the case-insensitive lookup (`shared_nodes_by_lower_name`) exists.

use crate::support::e2e::{at, Graph};
use ::resolve_driver::ReferenceResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};

fn cfml_build_url(file: &str, text: &str, language: Language, line: u32) -> Option<(String, ResolvedBy, f64)> {
    let mut ctx = MemoryContext::default();
    ctx.add_file(file, text);
    ctx.add_file("framework/one.cfc", "<cfcomponent>\n<cffunction name=\"buildURL\"></cffunction>\n</cfcomponent>\n");
    ctx.add_node(node("caller", NodeKind::File, file, file, file, language, 1));
    ctx.add_node(node("one::buildURL", NodeKind::Method, "buildURL", "one::buildURL", "framework/one.cfc", Language::Cfml, 107));
    let r = uref("caller", "buildUrl", EdgeKind::Calls.into(), file, language, line);
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_cfml_template_fuzzy_matches_component_method_case_insensitively", || {
        let found = cfml_build_url(
            "examples/qBall/layouts/default.cfm",
            "\n\n\n\n\n\n\n\n\n\n\n\n\n<cfoutput>#buildUrl('question.list')#</cfoutput>\n",
            Language::Cfml,
            14,
        );
        assert_eq!(found, Some(("one::buildURL".into(), ResolvedBy::Fuzzy, 0.5)));
    }),
    ("rit_cfscript_call_fuzzy_matches_cfml_method_at_family_confidence", || {
        let found = cfml_build_url("app/main.cfs", "buildUrl('question.list');\n", Language::Cfscript, 1);
        assert_eq!(found, Some(("one::buildURL".into(), ResolvedBy::Fuzzy, 0.5)));
    }),
    ("rit_lua_bare_call_fuzzy_matches_a_method", || {
        let graph = Graph::index(&[
            ("bench/http-cluster/worker.lua", "local function httpDecoder(emit)\n  return emit(err)\nend\n"),
            ("deps/core.lua", "local Emitter = {}\nfunction Emitter:emit(name, ...)\nend\n"),
        ]);
        let edges = at(&graph, "bench/http-cluster/worker.lua", 2, &[EdgeKind::Calls]);
        let targets: Vec<_> = edges.iter().map(|e| (e.3, e.4, e.6, e.7)).collect();
        assert_eq!(targets, [("deps/core.lua", "Emitter::emit", Some(0.5), Some("fuzzy"))]);
    }),
    ("rit_a_builtin_method_call_never_lands_on_another_files_closure_of_its_name", || {
        let graph = Graph::index(&[
            (
                "seed.ts",
                "export function readSeedState(raw: string): string {\n  function text(): string {\n    return raw.trim();\n  }\n  return text();\n}\n",
            ),
            (
                "fetch.ts",
                "export async function readOkText(settled: { value: Response }): Promise<string> {\n  // A chained receiver reaches the resolver as the bare method name.\n  return settled.value.text();\n}\n",
            ),
        ]);
        let edges = graph.edges();
        let calls_text = |from: &str| {
            edges
                .iter()
                .any(|e| e.starts_with(&format!("calls {from} -> ")) && e.contains("text (seed.ts:2)"))
        };
        assert!(!calls_text("readOkText"), "{edges:?}");
        assert!(calls_text("readSeedState"), "{edges:?}");
    }),
    ("rit_java_an_annotation_or_a_type_is_not_a_method_whose_name_differs_only_in_case", || {
        let graph = Graph::index(&[
            (
                "src/main/java/app/CharPredicate.java",
                "package app;\npublic interface CharPredicate {\n  boolean test(char c);\n}\n",
            ),
            (
                "src/main/java/app/Request.java",
                "package app;\npublic class Request {\n  public Object cookieManager() { return null; }\n}\n",
            ),
            (
                "src/test/java/app/ParserTest.java",
                "package app;\nimport org.junit.jupiter.api.Test;\nimport java.net.CookieManager;\npublic class ParserTest {\n  @Test void parses() {\n    Object manager = new CookieManager();\n  }\n}\n",
            ),
        ]);
        let edges = graph.edges();
        let wrong: Vec<&String> = edges
            .iter()
            .filter(|e| e.contains("::test (") || e.contains("::cookieManager ("))
            .collect();
        assert!(wrong.is_empty(), "{edges:?}");
    }),
];
