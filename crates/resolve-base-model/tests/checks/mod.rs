use crate::context::ResolutionContext;

/// Check a context containing module Main at src/main.cbl and one unindexed configuration file.
pub fn resolution_context(ctx: &dyn ResolutionContext) {
    let path = "src/main.cbl";
    let main = ctx.get_node_by_id("m").unwrap();
    assert_eq!((main.name.as_str(), main.file_path.as_str()), ("Main", path));
    assert_eq!(ctx.get_nodes_in_file(path), [main.clone()]);
    assert_eq!(ctx.get_nodes_by_name("Main"), [main.clone()]);
    assert_eq!(ctx.get_nodes_by_qualified_name("app.Main"), [main.clone()]);
    assert_eq!(&*ctx.shared_nodes_by_name("Main"), &[main.clone()]);
    assert_eq!(&*ctx.shared_nodes_in_file(path), &[main.clone()]);
    assert_eq!(&*ctx.shared_nodes_by_lower_name("mAIN"), &[main]);
    assert!(ctx.get_node_by_id("missing").is_none());
    assert!(ctx.get_nodes_by_name("main").is_empty());
    assert!(ctx.get_nodes_by_qualified_name("Main").is_empty());
    assert!(ctx.get_nodes_in_file("config").is_empty());
    assert_eq!(ctx.get_all_files(), [path]);
    assert!(ctx.has_cobol_module());
    assert_eq!(ctx.indexed_files_by_stem("MAIN"), [path]);
    assert!(ctx.indexed_files_by_stem("missing").is_empty());
    assert!(ctx.is_indexed_file(path));
    assert!(!ctx.is_indexed_file("config"));
    assert!(ctx.file_exists("config"));
    assert_eq!(ctx.read_file("config").as_deref(), Some("x"));
    assert_eq!(&*ctx.read_lines(path).unwrap(), ["module", ""]);
    assert!(ctx.read_lines("missing").is_none());
    assert!(ctx.is_directory("src"));
    assert_eq!(ctx.list_directories(""), ["src"]);
    assert!(ctx.list_directories("src").is_empty());
    assert!(ctx.get_supertype_nodes("m").is_empty());
    assert!(ctx.get_unresolved_supertype_names("m").is_empty());
    assert_eq!(ctx.supertype_generation(), 0);
}

/// Check a namespace import against an indexed export and an unrelated declaration.
pub fn import_strategy<C: ResolutionContext>(
    strategy: &dyn crate::driver::ImportStrategy,
    build: fn(Vec<shared_model::Node>, &[(&str, &str)], &[(&str, &str)]) -> C,
) {
    use crate::test_support::uref;
    use shared_model::fixtures::node;
    use crate::types::ResolvedBy;
    use shared_model::{EdgeKind, Language::Typescript, NodeKind::Function};
    let mut export = node("export", Function, "run", "run", "lib.ts", Typescript, 1);
    export.is_exported = Some(true);
    let other = shared_model::Node { id: "other".into(), file_path: "other.ts".into(), ..export.clone() };
    let file = |path| node(path, shared_model::NodeKind::File, path, path, path, Typescript, 1);
    let ctx = build(vec![file("lib.ts"), file("use.ts"), file("other.ts"), other, export], &[
        ("use.ts", "import * as tool from './lib';\ntool.run()"),
        ("lib.ts", "export function run() {}"),
        ("other.ts", "export function run() {}"),
    ], &[]);
    let call = |file, name| uref("caller", name, EdgeKind::Calls.into(), file, Typescript, 2);
    let r = call("use.ts", "tool.run");
    assert!(strategy.admits(&r, &ctx));
    assert!(strategy.binds_namespace(&r, "tool", &ctx));
    assert!(!strategy.binds_namespace(&r, "too", &ctx));
    let answer = strategy.resolve_via_import(&r, &ctx).unwrap();
    assert_eq!(answer.original, r);
    assert_eq!(answer.target_node_id, "export");
    assert_eq!((answer.resolved_by, answer.confidence), (ResolvedBy::Import, 0.9));
    for unbound in [call("use.ts", "toolkit.run"), call("other.ts", "tool.run")] {
        assert!(!strategy.admits(&unbound, &ctx));
        assert!(strategy.resolve_via_import(&unbound, &ctx).is_none());
    }
    let missing = call("use.ts", "tool.absent");
    assert!(strategy.admits(&missing, &ctx));
    assert!(strategy.resolve_via_import(&missing, &ctx).is_none());
}
