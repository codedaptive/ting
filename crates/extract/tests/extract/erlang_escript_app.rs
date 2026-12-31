// codechi:test rit
//! `extraction.test.ts` "escript and app resource files" (two cases): an escript behind a shebang is walked as a module,
//! and an OTP application resource term links its callback module and its dependency applications.

use ::shared::NodeKind;

use crate::erlang_support::{extract_erlang, names, CALLS};

#[test]
fn an_escript_behind_a_shebang_yields_its_functions_and_calls() {
    let code = r#"#!/usr/bin/env escript
%%! -smp enable

main([Path]) ->
    Result = analyze(Path),
    io:format("~p~n", [Result]).

analyze(Path) ->
    {ok, Bin} = file:read_file(Path),
    byte_size(Bin).
"#;
    let result = extract_erlang("bin/tool.escript", code);
    let functions: Vec<&str> = result.nodes.iter().filter(|n| n.kind == NodeKind::Function).map(|n| n.name.as_str()).collect();
    assert!(functions.contains(&"main"), "{functions:?}");
    assert!(functions.contains(&"analyze"), "{functions:?}");
    let calls = names(&result, CALLS);
    assert!(calls.contains(&"analyze/1"), "{calls:?}");
    assert!(calls.contains(&"io::format/2"), "{calls:?}");
}

#[test]
fn an_app_resource_file_links_its_callback_module_and_dependency_applications() {
    let code = r#"{application, sample, [
    {description, "Sample application"},
    {vsn, "1.0.0"},
    {registered, [sample_server]},
    {mod, {sample_app, []}},
    {applications, [kernel, stdlib, sample_core]},
    {included_applications, [sample_extra]},
    {env, [{limit, 100}]},
    {modules, []}
]}.
"#;
    let result = extract_erlang("src/sample.app.src", code);
    let refs: Vec<String> = result.unresolved_references.iter().map(|r| format!("{}:{}", r.reference_kind, r.reference_name)).collect();
    // The application-callback module is the app's entry point.
    assert!(refs.contains(&"references:sample_app".to_string()), "{refs:?}");
    // Dependencies are import references, including kernel and stdlib; resolution is not exercised here.
    assert!(refs.contains(&"imports:kernel".to_string()), "{refs:?}");
    assert!(refs.contains(&"imports:sample_core".to_string()), "{refs:?}");
    assert!(refs.contains(&"imports:sample_extra".to_string()), "{refs:?}");
    // Registered names and env keys carry no graph structure.
    assert!(!refs.iter().any(|r| r.ends_with(":sample_server")), "{refs:?}");
    assert!(!refs.iter().any(|r| r.ends_with(":limit")), "{refs:?}");
}
