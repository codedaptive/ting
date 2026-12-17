//! Confidence table rows for name resolution.

use super::{check, store_found, Row};

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_confidence_names", || {
        let rows: &[Row<'_>] = &[
            Row {
                method: "QN", case: "CFML dotted path to a matching directory", value: 0.9,
                by: "qualified-name", fork: "IX:4066", rust: "r/driver/cfml_component_path.rs:50",
                files: &[("Application.cfc", "<cfcomponent extends=\"framework.one\"></cfcomponent>\n"), ("framework/one.cfc", "<cfcomponent></cfcomponent>\n")],
                from: "Application.cfc", target: "framework/one.cfc::one", imports: false,
            },
            Row {
                method: "QN", case: "CFML dotted path mapped to project root", value: 0.8,
                by: "qualified-name", fork: "IX:4066", rust: "r/driver/cfml_component_path.rs:50",
                files: &[("Application.cfc", "<cfcomponent extends=\"wheels.one\"></cfcomponent>\n"), ("one.cfc", "<cfcomponent></cfcomponent>\n")],
                from: "Application.cfc", target: "one.cfc::one", imports: false,
            },
            Row {
                method: "FilePath", case: "CFML relative component path", value: 0.95,
                by: "file-path", fork: "IX:4019", rust: "r/driver/cfml_component_path.rs:81",
                files: &[("examples/sub/app.cfc", "<cfcomponent extends=\"../base\"></cfcomponent>\n"), ("examples/base.cfc", "<cfcomponent></cfcomponent>\n")],
                from: "examples/sub/app.cfc", target: "examples/base.cfc::base", imports: false,
            },
            Row {
                method: "IM", case: "CFML constructed component call", value: 0.9,
                by: "instance-method", fork: "IX:4087", rust: "r/driver/match_cfml_constructed_call.rs:54",
                files: &[("core/dao/Main.cfc", "<cfcomponent>\n<cffunction name=\"go\">\n<cfset x = new UserDAO().init()>\n</cffunction>\n</cfcomponent>\n"), ("core/dao/UserDAO.cfc", "<cfcomponent>\n<cffunction name=\"init\"></cffunction>\n</cfcomponent>\n")],
                from: "core/dao/Main.cfc", target: "UserDAO::init", imports: false,
            },
            Row {
                method: "FilePath", case: "file path exact", value: 0.95,
                by: "file-path", fork: "NM:91", rust: "r/name_match/match_by_file_path.rs:34",
                files: &[("src/app.js", "import 'lib/X.js';\n"), ("lib/X.js", "export {};\n")],
                from: "src/app.js", target: "lib/X.js", imports: false,
            },
            Row {
                method: "FilePath", case: "file path only basename", value: 0.7,
                by: "file-path", fork: "NM:120", rust: "r/name_match/match_by_file_path.rs:44",
                files: &[("src/app.js", "import 'missing/X.js';\n"), ("actual/X.js", "export {};\n")],
                from: "src/app.js", target: "actual/X.js", imports: false,
            },
            Row {
                method: "FilePath", case: "suffix file path", value: 0.85,
                by: "file-path", fork: "NM:110", rust: "r/name_match/match_by_file_path.rs:41",
                files: &[("DashboardAssets/app.js", "import '/OrbitControls.js';\n"), ("DashboardAssets/OrbitControls.js", "export class OrbitControls {}\n")],
                from: "DashboardAssets/app.js", target: "DashboardAssets/OrbitControls.js", imports: false,
            },
            Row {
                method: "EM", case: "Erlang local arity", value: 0.95,
                by: "exact-match", fork: "NM:32744", rust: "r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:49",
                files: &[("src/main.erl", "-module(main).\nf(A, B) -> A + B.\n\n\ncaller() -> f(1, 2).\n")],
                from: "src/main.erl", target: "main::f/2", imports: false,
            },
            Row {
                method: "EM", case: "Erlang imported arity", value: 0.9,
                by: "exact-match", fork: "NM:32752", rust: "r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:56",
                files: &[("src/main.erl", "-module(main).\n-import(wanted, [f/2]).\n\n\ncaller() -> f(1, 2).\n"), ("src/wanted.erl", "-module(wanted).\nf(A, B) -> A + B.\n"), ("src/other.erl", "-module(other).\nf(A, B) -> A + B.\n")],
                from: "src/main.erl", target: "wanted::f/2", imports: false,
            },
            Row {
                method: "EM", case: "Erlang single header arity", value: 0.8,
                by: "exact-match", fork: "NM:32760", rust: "r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:65",
                files: &[("src/main.erl", "-module(main).\n\n\n\ncaller() -> f(1, 2).\n"), ("include/header.hrl", "f(A, B) -> A + B.\n")],
                from: "src/main.erl", target: "header::f/2", imports: false,
            },
            Row {
                method: "EM", case: "Erlang nearest header arity", value: 0.7,
                by: "exact-match", fork: "NM:32768", rust: "r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:69",
                files: &[("src/app/main.erl", "-module(main).\n\n\n\ncaller() -> f(1, 2).\n"), ("src/app/near.hrl", "f(A, B) -> A + B.\n"), ("other/far.hrl", "f(A, B) -> A + B.\n")],
                from: "src/app/main.erl", target: "near::f/2", imports: false,
            },
            Row {
                method: "EM", case: "Erlang distant header arity", value: 0.4,
                by: "exact-match", fork: "NM:32768", rust: "r/name_match/match_by_qualified_name/erlang/match_erlang_arity.rs:69",
                files: &[("src/app/main.erl", "-module(main).\n\n\n\ncaller() -> f(1, 2).\n"), ("src/near.hrl", "f(A, B) -> A + B.\n"), ("other/far.hrl", "f(A, B) -> A + B.\n")],
                from: "src/app/main.erl", target: "near::f/2", imports: false,
            },
            Row {
                method: "EM",
                case: "single exact name in same language family",
                value: 0.9,
                by: "exact-match",
                fork: "NM:14709",
                rust: "r/name_match/match_by_exact_name.rs:154",
                files: &[
                    ("callee.js", "function helper() {}\n"),
                    ("caller.js", "function caller() { helper(); }\n"),
                ],
                from: "caller.js",
                target: "helper",
                imports: false,
            },
            Row {
                method: "EM", case: "single exact name across families", value: 0.5,
                by: "exact-match", fork: "NM:14709", rust: "r/name_match/match_by_exact_name.rs:152",
                files: &[("query.cfm", "BuildURL();\n"), ("helper.cfc", "function BuildURL() {}\n")],
                from: "query.cfm", target: "BuildURL", imports: false,
            },
            Row {
                method: "Fuzzy", case: "case-folded name across families", value: 0.3,
                by: "fuzzy", fork: "NM:32209", rust: "r/name_match/fuzzy/match_fuzzy.rs:112",
                files: &[("query.cfm", "buildUrl();\n"), ("helper.cfc", "function BuildURL() {}\n")],
                from: "query.cfm", target: "BuildURL", imports: false,
            },
            Row {
                method: "QN", case: "qualified name only hit", value: 0.95,
                by: "qualified-name", fork: "NM:15275", rust: "r/name_match/match_by_qualified_name.rs:84",
                files: &[("caller.ts", "Thing.run();\n"), ("target.ts", "class Thing {}\n")],
                from: "caller.ts", target: "Thing.run", imports: false,
            },
            Row {
                method: "QN", case: "qualified name own file among hits", value: 0.95,
                by: "qualified-name", fork: "NM:15290", rust: "r/name_match/match_by_qualified_name.rs:89",
                files: &[("caller.ts", "Thing.run();\n"), ("target.ts", "class Thing {}\n")],
                from: "caller.ts", target: "Thing.run", imports: false,
            },
            Row {
                method: "QN", case: "qualified suffix at scope boundary", value: 0.85,
                by: "qualified-name", fork: "NM:15344", rust: "r/name_match/match_by_qualified_name.rs:120",
                files: &[("caller.ts", "Thing.run();\n"), ("target.ts", "class Thing {}\n")],
                from: "caller.ts", target: "Outer::Thing.run", imports: false,
            },
            Row {
                method: "QN", case: "qualified Erlang one arity", value: 0.85,
                by: "qualified-name", fork: "NM:15318", rust: "r/name_match/match_by_qualified_name/erlang/match_erlang_qualified.rs:37",
                files: &[("main.erl", "caller() -> apply(wanted, f, Args).\n"), ("wanted.erl", "f(A, B) -> A + B.\n")],
                from: "main.erl", target: "wanted::f/2", imports: false,
            },
            Row {
                method: "EM", case: "ArkUI decorated attribute", value: 0.85,
                by: "exact-match", fork: "NM:32660", rust: "r/name_match/match_arkui_attribute.rs:42",
                files: &[("call.ets", "Text().cardStyle()\n"), ("helpers.ets", "@Styles function cardStyle() {}\n")],
                from: "call.ets", target: "cardStyle", imports: false,
            },
            Row {
                method: "QN", case: "other supertype named", value: 0.8,
                by: "qualified-name", fork: "NM:32344", rust: "r/name_match/other_supertype_named.rs:74",
                files: &[("a/Base.scala", "class Same extends Same {}\n"), ("b/Other.scala", "class Same {}\n")],
                from: "a/Base.scala", target: "Same", imports: false,
            },
            Row {
                method: "Fuzzy",
                case: "Lua method in same language family",
                value: 0.5,
                by: "fuzzy",
                fork: "NM:32209",
                rust: "r/name_match/fuzzy/match_fuzzy.rs:110",
                files: &[
                    ("bench/http-cluster/worker.lua", "local function httpDecoder(emit)\n  return emit(err)\nend\n"),
                    ("deps/core.lua", "local Emitter = {}\nfunction Emitter:emit(name, ...)\nend\n"),
                ],
                from: "bench/http-cluster/worker.lua",
                target: "Emitter::emit",
                imports: false,
            },
        ];
        check(rows, |row| {
    use ::resolve_driver::ReferenceResolver;
            use resolve_context_memory::MemoryContext;
            use resolve_base_model::context::ResolutionContext;
            use ::resolve_base_model::test_support::uref;
            use shared_model::fixtures::node;
            use ::shared_model::{EdgeKind, Language, NodeKind};

            if matches!(row.case,
                "single exact name across families" | "case-folded name across families"
                | "qualified name only hit" | "qualified name own file among hits"
                | "qualified suffix at scope boundary" | "qualified Erlang one arity"
                | "ArkUI decorated attribute" | "other supertype named") {
                let mut ctx = MemoryContext::default();
                for (file, text) in row.files {
                    ctx.add_file(file, text);
                }
                let (language, name, kind, caller_kind, caller_name, target_name, target_kind, target_language) = match row.case {
                    "single exact name across families" => (Language::Cfquery, "BuildURL", EdgeKind::Calls, NodeKind::Function, "caller", "BuildURL", NodeKind::Function, Language::Cfml),
                    "case-folded name across families" => (Language::Cfquery, "buildUrl", EdgeKind::Calls, NodeKind::Function, "caller", "BuildURL", NodeKind::Function, Language::Cfml),
                    "qualified Erlang one arity" => (Language::Erlang, "wanted::f", EdgeKind::Calls, NodeKind::Function, "caller", "f", NodeKind::Function, Language::Erlang),
                    "ArkUI decorated attribute" => (Language::Arkts, ".cardStyle", EdgeKind::Calls, NodeKind::Function, "caller", "cardStyle", NodeKind::Function, Language::Arkts),
                    "other supertype named" => (Language::Scala, "Same", EdgeKind::Extends, NodeKind::Class, "Same", "Same", NodeKind::Class, Language::Scala),
                    _ => (Language::Typescript, "Thing.run", EdgeKind::Calls, NodeKind::Function, "caller", "run", NodeKind::Method, Language::Typescript),
                };
                ctx.add_node(node("caller", caller_kind, caller_name, caller_name, row.from, language, 1));
                let target_file = if row.case == "qualified name own file among hits" { row.from } else { row.files[1].0 };
                let mut target = node("target", target_kind, target_name, row.target, target_file, target_language, 1);
                if row.case == "ArkUI decorated attribute" {
                    target.decorators = Some(vec!["Styles".into()]);
                }
                ctx.add_node(target);
                if row.case == "qualified name own file among hits" {
                    ctx.add_node(node("other", NodeKind::Method, "run", row.target, row.files[1].0, Language::Typescript, 1));
                }
                let mut reference = uref("caller", name, kind.into(), row.from, language, 1);
                if row.case == "other supertype named" {
                    reference.column = 19;
                }
                let resolver = ReferenceResolver::new(&ctx);
                let Some(resolved) = resolver.resolve_one(&reference) else { return vec![]; };
                return resolver.create_edges(&[resolved]).into_iter()
                    .filter(|edge| edge.target == "target")
                    .filter_map(|edge| {
                        let metadata = edge.metadata?;
                        Some((metadata.get("confidence")?.as_f64()?, metadata.get("resolvedBy")?.as_str()?.to_owned()))
                    }).collect();
            }
            if row.case.starts_with("Erlang ") {
                let mut ctx = MemoryContext::default();
                ctx.add_node(node(
                    "caller",
                    NodeKind::Function,
                    "caller",
                    "main::caller/0",
                    row.from,
                    Language::Erlang,
                    5,
                ));
                for (file, text) in row.files {
                    ctx.add_file(file, text);
                    if text.contains("f(A, B)") {
                        let stem = file.rsplit('/').next().unwrap().split('.').next().unwrap();
                        ctx.add_node(node(
                            file,
                            NodeKind::Function,
                            "f",
                            &format!("{stem}::f/2"),
                            file,
                            Language::Erlang,
                            1,
                        ));
                    }
                }
                let resolver = ReferenceResolver::new(&ctx);
                let reference = uref(
                    "caller",
                    "f/2",
                    EdgeKind::Calls.into(),
                    row.from,
                    Language::Erlang,
                    5,
                );
                let Some(resolved) = resolver.resolve_one(&reference) else {
                    return vec![];
                };
                return resolver
                    .create_edges(&[resolved])
                    .into_iter()
                    .filter(|edge| {
                        ctx.get_node_by_id(&edge.target)
                            .is_some_and(|n| n.qualified_name == row.target)
                    })
                    .filter_map(|edge| {
                        let metadata = edge.metadata?;
                        Some((
                            metadata.get("confidence")?.as_f64()?,
                            metadata.get("resolvedBy")?.as_str()?.to_owned(),
                        ))
                    })
                    .collect();
            }
            if !row.from.ends_with(".cfc") {
                return store_found(row);
            }
            let mut ctx = MemoryContext::default();
            for (file, text) in row.files {
                ctx.add_file(file, text);
                let name = file
                    .rsplit('/')
                    .next()
                    .unwrap()
                    .strip_suffix(".cfc")
                    .unwrap();
                ctx.add_node(node(
                    file,
                    NodeKind::Class,
                    name,
                    &format!("{file}::{name}"),
                    file,
                    Language::Cfml,
                    1,
                ));
            }
            let (from, reference, kind, line) = match row.case {
                "CFML dotted path to a matching directory" => {
                    (row.from, "framework.one", EdgeKind::Extends, 1)
                }
                "CFML dotted path mapped to project root" => {
                    (row.from, "wheels.one", EdgeKind::Extends, 1)
                }
                "CFML relative component path" => (row.from, "../base", EdgeKind::Extends, 1),
                "CFML constructed component call" => {
                    ctx.add_node(node(
                        "caller",
                        NodeKind::Method,
                        "go",
                        "Main::go",
                        row.from,
                        Language::Cfml,
                        2,
                    ));
                    let mut target = node(
                        "target",
                        NodeKind::Method,
                        "init",
                        row.target,
                        "core/dao/UserDAO.cfc",
                        Language::Cfml,
                        2,
                    );
                    target.end_line = 2;
                    ctx.add_node(target);
                    ("caller", "UserDAO().init", EdgeKind::Calls, 3)
                }
                _ => unreachable!(),
            };
            let resolver = ReferenceResolver::new(&ctx);
            let reference = uref(from, reference, kind.into(), row.from, Language::Cfml, line);
            let Some(resolved) = resolver.resolve_one(&reference) else {
                return vec![];
            };
            let target = if row.case == "CFML constructed component call" {
                "target"
            } else {
                row.files[1].0
            };
            resolver
                .create_edges(&[resolved])
                .into_iter()
                .filter(|edge| edge.target == target)
                .filter_map(|edge| {
                    let metadata = edge.metadata?;
                    Some((
                        metadata.get("confidence")?.as_f64()?,
                        metadata.get("resolvedBy")?.as_str()?.to_owned(),
                    ))
                })
                .collect()
        });
    }),
];
