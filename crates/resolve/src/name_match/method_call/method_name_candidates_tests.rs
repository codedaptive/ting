// codechi:test rit
//! The methods a by-name guess chooses among.

use crate::name_match::ExactNameMemo;
use super::method_name_candidates::method_name_candidates;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, qn: &str, file: &str, language: Language) -> Node {
    let name = qn.rsplit("::").next().unwrap();
    node(id, NodeKind::Method, name, qn, file, language, 1)
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn zut_same_language_first_and_no_test_method_from_production() {
    let ctx = context_of(vec![
        method("s", "Store::save", "Sources/S.swift", Language::Swift),
        method("k", "Repo::save", "a/R.kt", Language::Kotlin),
        method("t", "Fake::save", "Tests/FakeTests.swift", Language::Swift),
    ]);
    let r = uref(
        "c",
        "x.save",
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        1,
    );
    let (targets, narrowed, scoped) = method_name_candidates("x", "save", &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new()).unwrap();
    assert_eq!((ids(&targets), narrowed, scoped), (vec!["s"], false, false));
    let r = uref(
        "c",
        "x.save",
        EdgeKind::Calls.into(),
        "Tests/UTests.swift",
        Language::Swift,
        1,
    );
    let (targets, _, _) = method_name_candidates("x", "save", &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new()).unwrap();
    assert_eq!(ids(&targets), ["s", "t"]);
}

#[test]
fn zut_a_dispatched_view_action_narrows_and_a_nested_method_scopes_out() {
    let mut f = node(
        "f",
        NodeKind::Function,
        "run",
        "run",
        "Sources/S.swift",
        Language::Swift,
        1,
    );
    f.end_line = 9;
    let mut nested = method(
        "n",
        "run::Local::update",
        "Sources/S.swift",
        Language::Swift,
    );
    nested.start_line = 3;
    nested.end_line = 4;
    let ctx = context_of(vec![
        method("v", "ListView::update", "Sources/V.swift", Language::Swift),
        method("m", "Model::update", "Sources/M.swift", Language::Swift),
        f,
        nested,
    ]);
    let r = uref(
        "c",
        "x.update",
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        20,
    );
    let (targets, narrowed, scoped) = method_name_candidates("x", "update", &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new()).unwrap();
    assert_eq!((ids(&targets), narrowed, scoped), (vec!["m"], true, true));
}

#[test]
fn zut_above_the_ceiling_there_is_no_guess() {
    let many: Vec<Node> = (0..501)
        .map(|i| {
            method(
                &format!("m{i}"),
                &format!("T{i}::go"),
                "Sources/S.swift",
                Language::Swift,
            )
        })
        .collect();
    let ctx = context_of(many);
    let r = uref(
        "c",
        "x.go",
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        1,
    );
    assert!(method_name_candidates("x", "go", &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new()).is_none());
}

fn js_candidates(ctx: &MemoryContext, receiver: &str, name: &str) -> (Vec<String>, bool, bool) {
    let r = uref("c", &format!("{receiver}.{name}"), EdgeKind::Calls.into(), "app.js", Language::Javascript, 2);
    let (targets, narrowed, scoped) =
        method_name_candidates(receiver, name, &r, ctx, &ExactNameMemo::default(), &JsImportResolver::new()).unwrap();
    let mut ids: Vec<String> = targets.into_iter().map(|n| n.id).collect();
    ids.sort();
    (ids, narrowed, scoped)
}

#[test]
fn zut_the_js_filters_leave_other_languages_alone() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/U.swift", "import Cam\nCam.open()\n");
    ctx.add_node(method("own", "App::open", "Sources/U.swift", Language::Swift));
    let r = uref("c", "Cam.open", EdgeKind::Calls.into(), "Sources/U.swift", Language::Swift, 2);
    let (targets, narrowed, _) = method_name_candidates("Cam", "open", &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new()).unwrap();
    assert_eq!((ids(&targets), narrowed), (vec!["own"], false));
}

/// Fork name-matcher.ts:24833, :25340: a C# receiver that is a local of a built-in type keeps only extension
/// methods; a project-typed one keeps them all. Each row: the receiver of `Trim2` on line 5 and the ids kept.
#[test]
fn zut_a_csharp_built_in_local_keeps_only_extension_methods() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Use.cs", "class Use\n{\n    void Go(string s, Text t)\n    {\n        s.Trim2(); t.Trim2();\n    }\n}\n");
    ctx.add_file("Ext.cs", "static class Ext\n{\n    public static string Trim2(this string s) { return s; }\n}\n");
    ctx.add_file("Text.cs", "class Text\n{\n    public string Trim2() { return \"\"; }\n}\n");
    let mut go = node("go", NodeKind::Method, "Go", "Use::Go", "Use.cs", Language::Csharp, 3);
    go.end_line = 6;
    ctx.add_node(go);
    let mut ext = node("ext", NodeKind::Method, "Trim2", "Ext::Trim2", "Ext.cs", Language::Csharp, 3);
    ext.end_line = 3;
    ctx.add_node(ext);
    let mut own = node("own", NodeKind::Method, "Trim2", "Text::Trim2", "Text.cs", Language::Csharp, 3);
    own.end_line = 3;
    ctx.add_node(own);
    for (receiver, expected) in [("s", vec!["ext"]), ("t", vec!["ext", "own"])] {
        let r = uref("go", &format!("{receiver}.Trim2"), EdgeKind::Calls.into(), "Use.cs", Language::Csharp, 5);
        let (targets, narrowed, scoped) = method_name_candidates(receiver, "Trim2", &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new()).unwrap();
        assert_eq!((ids(&targets), narrowed, scoped), (expected, false, false), "{receiver}");
    }
}

mod integration {
    use super::*;

    #[test]
    fn zit_an_imported_js_receiver_takes_no_method_of_the_calling_file() {
        // name-matcher.ts:25348-25351: the caller's file is ruled out and the set is narrowed.
        let mut ctx = MemoryContext::default();
        ctx.add_file("app.js", "import Cam from './cam';\nCam.open();\n");
        ctx.add_node(method("own", "App::open", "app.js", Language::Javascript));
        ctx.add_node(method("far", "Cam::open", "cam.js", Language::Javascript));
        assert_eq!(js_candidates(&ctx, "Cam", "open"), (vec!["far".to_string()], true, false));
        assert_eq!(
            js_candidates(&ctx, "cam", "open"),
            (vec!["far".to_string(), "own".to_string()], false, false)
        );
    }

    #[test]
    fn zit_a_vue_component_method_is_kept_only_for_this_in_its_own_file() {
        // name-matcher.ts:25389-25392.
        let mut ctx = MemoryContext::default();
        ctx.add_file("app.js", "form.handleLogin();\n");
        ctx.add_node(method("vue", "index::handleLogin", "index.vue", Language::Javascript));
        assert_eq!(js_candidates(&ctx, "form", "handleLogin"), (vec![], true, false));
        let r = uref("c", "this.handleLogin", EdgeKind::Calls.into(), "index.vue", Language::Javascript, 2);
        let (targets, narrowed, _) =
            method_name_candidates("this", "handleLogin", &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new()).unwrap();
        assert_eq!((ids(&targets), narrowed), (vec!["vue"], false));
    }

    #[test]
    fn zit_a_react_lifecycle_method_goes_unless_the_receiver_is_this_or_super() {
        // name-matcher.ts:25397-25400.
        let mut ctx = MemoryContext::default();
        ctx.add_file("app.js", "root.render(app);\n");
        ctx.add_file("App.js", "class App extends React.Component {\n  render() {}\n}\n");
        let mut class = node("App", NodeKind::Class, "App", "App", "App.js", Language::Javascript, 1);
        class.end_line = 3;
        ctx.add_node(class);
        let mut render = node("render", NodeKind::Method, "render", "App::render", "App.js", Language::Javascript, 2);
        render.end_line = 2;
        ctx.add_node(render);
        assert_eq!(js_candidates(&ctx, "root", "render"), (vec![], true, false));
        assert_eq!(js_candidates(&ctx, "super", "render"), (vec!["render".to_string()], false, false));
    }
}

#[test]
fn zut_kotlin_extension_scope_and_number_bitwise_filters() {
    // name-matcher.ts:25329-25335: a Kotlin extension the calling file cannot see is no candidate and narrows
    // nothing; :25354-25360: a bitwise infix on a number type goes and narrows.
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/Result.kt", "package com.r\nfun Result.asErr() = this\n");
    ctx.add_file("a/Bits.kt", "package com.a\ninfix fun Byte.and(m: Int) = 0\n");
    ctx.add_file("a/Flags.kt", "package com.a\nclass Flags {\n  infix fun and(o: Flags) = o\n}\n");
    ctx.add_file("a/Use.kt", "package com.a\n");
    ctx.add_file("a/Imp.kt", "package com.a\nimport com.r.asErr\n");
    ctx.add_node(method("asErr", "Result::asErr", "lib/Result.kt", Language::Kotlin));
    ctx.add_node(method("byte", "Byte::and", "a/Bits.kt", Language::Kotlin));
    ctx.add_node(method("flags", "com.a::Flags::and", "a/Flags.kt", Language::Kotlin));
    for (receiver, name, from, expected) in [
        ("firstError", "asErr", "a/Use.kt", (vec![], false, false)),
        ("firstError", "asErr", "a/Imp.kt", (vec!["asErr"], false, false)),
        ("mask", "and", "a/Use.kt", (vec!["flags"], true, false)),
    ] {
        let r = uref("c", &format!("{receiver}.{name}"), EdgeKind::Calls.into(), from, Language::Kotlin, 2);
        let (targets, narrowed, scoped) =
            method_name_candidates(receiver, name, &r, &ctx, &ExactNameMemo::default(), &JsImportResolver::new()).unwrap();
        assert_eq!((ids(&targets), narrowed, scoped), expected, "{receiver}.{name} from {from}");
    }
}
