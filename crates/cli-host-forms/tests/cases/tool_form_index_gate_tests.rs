mod integration {
    use cli_host_forms::ToolFormIndexGate;
    use server_core::projects::OpenProjects;
    use tool_protocol::contracts;
    use shared::{test_repo::init_repo, Language};
    use std::sync::Arc;
    use tool_support::project::open_indexed_project;
    use tool_support::project::test_project::TestProject;

    /// A git repository whose index holds `vendor/child/src/deep/sub/leaf.ts` when `covered`, with the ignored
    /// repository `vendor/child` nested in it.
    fn nested(covered: bool) -> TestProject {
        let files = if covered { vec![("vendor/child/src/deep/sub/leaf.ts", Language::Typescript, 1)] } else { vec![] };
        let p = TestProject::new("blast-gate-nested", &files, false);
        init_repo(p.root());
        std::fs::write(p.root().join(".gitignore"), "vendor/\n").unwrap();
        init_repo(&p.root().join("vendor/child"));
        p
    }

    #[test]
    fn rit_uncovered_only_for_a_nested_repository_the_index_holds_nothing_under() {
        let rows = [
            ("blast", false, "vendor/child", true),
            ("orphans", false, "vendor/child", true),
            ("explore", false, "vendor/child", false),
            ("blast", true, "vendor/child", false),
            ("orphans", true, "vendor/child", false),
            ("blast", false, "src", false),
        ];
        for (tool, covered, start, expected) in rows {
            let p = nested(covered);
            let projects = OpenProjects::new(Arc::new(open_indexed_project), None);
            contracts::cli_index_gate(&ToolFormIndexGate, &projects, p.root(), &[
                (tool, &p.root().join(start), None, expected),
                (tool, p.root(), None, false),
                (tool, &p.root().join(start), Some(".missing"), false),
            ]);
        }
    }
}
