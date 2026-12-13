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
