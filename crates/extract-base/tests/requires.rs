use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use extract_base::commonjs::commonjs_require_refs;

fn names(path: &str, src: &str, language: Language) -> Vec<String> {
    commonjs_require_refs(path, src, language)
        .into_iter()
        .map(|r| r.reference_name)
        .collect()
}

#[test]
fn local_requires_are_imports_from_the_file_and_packages_are_not() {
    // The fork's commonjs-require-imports test: Express's lib/express.js.
    let src = "var EventEmitter = require('events').EventEmitter;\nvar mixin = require('merge-descriptors');\n\
               var proto = require('./application');\nvar req = require(\"./request\");\n";
    let refs = commonjs_require_refs("lib/express.js", src, Language::Javascript);
    let got: Vec<(&str, u32, u32)> = refs.iter().map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(got, vec![("./application", 3, 12), ("./request", 4, 10)]);
    let first = &refs[0];
    assert_eq!(first.from_node_id, "file:lib/express.js");
    assert_eq!(first.reference_kind, ReferenceKind::Edge(EdgeKind::Imports));
    assert_eq!(first.file_path.as_deref(), Some("lib/express.js"));
    assert_eq!(first.language, Some(Language::Javascript));
    assert_eq!(
        names("test/app.js", "var express = require('..');\n", Language::Javascript),
        vec![".."]
    );
}

#[test]
fn import_equals_comments_members_and_holes_make_none() {
    let src = "import helper = require('./helper');\n// require('./commented')\n/* require('./block') */\n\
               foo.require('./member'); require.resolve('./prop'); require(`./${x}`); $require('./dollar');\n";
    assert!(names("src/main.ts", src, Language::Typescript).is_empty());
    assert_eq!(
        names(
            "a.ts",
            "import type T = require('./t');\nconst t = require('./t');\n",
            Language::Typescript
        ),
        vec!["./t"]
    );
}

#[test]
fn each_specifier_once_aliases_and_rooted_paths_count_and_other_languages_have_none() {
    let src = "require('./a'); require( './a' ); require(`@/lib/x`); require('~/y'); require('#z'); require('/abs');\n";
    assert_eq!(names("a.js", src, Language::Jsx), vec!["./a", "@/lib/x", "~/y", "#z", "/abs"]);
    assert!(names("a.py", src, Language::Python).is_empty());
    assert!(names("a.js", "const x = 1;", Language::Javascript).is_empty());
}

#[test]
fn columns_count_utf16_units() {
    let refs = commonjs_require_refs("a.js", "const é🌿 = require('./x');", Language::Javascript);
    assert_eq!((refs[0].line, refs[0].column), (1, 12));
}
