// codechi:test rit
//! Typed calls share project configuration for the life of a resolver run.

mod integration {
    use std::cell::Cell;

    use super::super::ReferenceResolver;
    use ::resolve_base::context::{MemoryContext, ResolutionContext};
    use ::resolve_base::test_support::{node, uref};
    use ::shared::{EdgeKind, Language, Node, NodeKind};

    #[derive(Default)]
    struct CountingContext {
        memory: MemoryContext,
        tsconfig_reads: Cell<usize>,
    }

    impl ResolutionContext for CountingContext {
        fn get_nodes_in_file(&self, path: &str) -> Vec<Node> { self.memory.get_nodes_in_file(path) }
        fn get_nodes_by_name(&self, name: &str) -> Vec<Node> { self.memory.get_nodes_by_name(name) }
        fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> { self.memory.get_nodes_by_qualified_name(name) }
        fn get_node_by_id(&self, id: &str) -> Option<Node> { self.memory.get_node_by_id(id) }
        fn get_all_files(&self) -> Vec<String> { self.memory.get_all_files() }
        fn is_indexed_file(&self, path: &str) -> bool { self.memory.is_indexed_file(path) }
        fn read_file(&self, path: &str) -> Option<String> {
            if path == "tsconfig.json" { self.tsconfig_reads.set(self.tsconfig_reads.get() + 1); }
            self.memory.read_file(path)
        }
        fn file_exists(&self, path: &str) -> bool { self.memory.file_exists(path) }
        fn is_directory(&self, path: &str) -> bool { self.memory.is_directory(path) }
        fn list_directories(&self, path: &str) -> Vec<String> { self.memory.list_directories(path) }
        fn get_supertype_nodes(&self, id: &str) -> Vec<Node> { self.memory.get_supertype_nodes(id) }
        fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> { self.memory.get_unresolved_supertype_names(id) }
    }

    fn add_class(ctx: &mut MemoryContext, path: &str, class_id: &str, method_id: &str, source: &str) {
        ctx.add_file(path, source);
        let mut class = node(class_id, NodeKind::Class, "Logger", "Logger", path, Language::Typescript, 1);
        class.is_exported = Some(true);
        ctx.add_node(class);
        ctx.add_node(node(method_id, NodeKind::Method, "info", "Logger::info", path, Language::Typescript, 1));
    }

    fn fixture(workspace: bool, import: &str, ambient: bool) -> CountingContext {
        let mut ctx = CountingContext::default();
        let root = if workspace {
            r#"{"workspaces":["packages/*"],"dependencies":{"pino":"1"}}"#
        } else {
            r#"{"dependencies":{"pino":"1"}}"#
        };
        ctx.memory.add_disk_file("package.json", root);
        if workspace {
            ctx.memory.add_disk_file("packages/member/package.json", r#"{"name":"member"}"#);
        }
        ctx.memory.add_disk_file("tsconfig.json", r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["src/b/*"]}}}"#);
        for path in ["src/use.ts", "src/use2.ts"] {
            ctx.memory.add_file(path, &format!("import {{ Logger }} from '{import}';\nconst x = new Logger();\nx.info();\n"));
        }
        add_class(&mut ctx.memory, "src/a/logger.ts", "decoy-class", "decoy-info", "export class Logger { info() {} }");
        add_class(&mut ctx.memory, "src/b/logger.ts", "project-class", "project-info", "export class Logger { info() {} }");
        if ambient {
            add_class(&mut ctx.memory, "src/pino.d.ts", "ambient-class", "ambient-info", "declare module 'pino' { export class Logger { info(): void } }");
        }
        ctx
    }

    fn call(resolver: &ReferenceResolver<'_>, path: &str) -> Option<String> {
        let r = uref("caller", "x.info", EdgeKind::Calls.into(), path, Language::Typescript, 3);
        resolver.resolve_one(&r).map(|answer| answer.target_node_id)
    }

    #[test]
    fn zit_config_per_run_workspace_alias_pins_project_file() {
        let ctx = fixture(true, "@project/logger", false);
        assert_eq!(call(&ReferenceResolver::new(&ctx), "src/use.ts").as_deref(), Some("project-info"));
    }

    #[test]
    fn zit_config_per_run_no_workspace_relative_pins_project_file() {
        let ctx = fixture(false, "./b/logger", false);
        assert_eq!(call(&ReferenceResolver::new(&ctx), "src/use.ts").as_deref(), Some("project-info"));
    }

    #[test]
    fn zit_config_per_run_workspace_ambient_package_pins_declaration() {
        let ctx = fixture(true, "pino", true);
        assert_eq!(call(&ReferenceResolver::new(&ctx), "src/use.ts").as_deref(), Some("ambient-info"));
    }

    #[test]
    fn zit_config_per_run_no_workspace_ambient_package_pins_declaration() {
        let ctx = fixture(false, "pino", true);
        assert_eq!(call(&ReferenceResolver::new(&ctx), "src/use.ts").as_deref(), Some("ambient-info"));
    }

    #[test]
    fn zit_config_per_run_workspace_undeclared_ambient_has_no_target() {
        let ctx = fixture(true, "pino", false);
        assert_eq!(call(&ReferenceResolver::new(&ctx), "src/use.ts"), None);
    }

    #[test]
    fn zit_config_per_run_no_workspace_undeclared_ambient_has_no_target() {
        let ctx = fixture(false, "pino", false);
        assert_eq!(call(&ReferenceResolver::new(&ctx), "src/use.ts"), None);
    }

    /// Root aliases are loaded once per ProjectConfig; two outside-package calls exercise both the import probe
    /// and outside classification, so one root tsconfig read proves they share a config until caches are cleared.
    #[test]
    fn zit_config_per_run_typed_calls_share_config_and_clear_refreshes_it() {
        let ctx = fixture(true, "pino", true);
        let mut resolver = ReferenceResolver::new(&ctx);
        assert_eq!(call(&resolver, "src/use.ts").as_deref(), Some("ambient-info"));
        assert_eq!(call(&resolver, "src/use2.ts").as_deref(), Some("ambient-info"));
        assert_eq!(ctx.tsconfig_reads.get(), 1);
        resolver.clear_caches();
        assert_eq!(call(&resolver, "src/use2.ts").as_deref(), Some("ambient-info"));
        assert_eq!(ctx.tsconfig_reads.get(), 2);
    }
}
