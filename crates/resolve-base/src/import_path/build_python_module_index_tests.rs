// codechi:test zut
//! `build_python_module_index`: the roots it records and how far each reaches, seen through
//! `resolve_python_module`.

use super::resolve_python_module::resolve_python_module;
use super::test_fixture::python_index as index;

mod integration {
    use super::*;
    use crate::context::MemoryContext;
    use crate::import_path::build_python_module_index;

    #[test]
    fn zit_declared_package_roots() {
        for (label, dirs, config, expected) in [
            (
                "pytest",
                &["lib"][..],
                Some("[tool.pytest.ini_options]\npythonpath = [\"lib\"]"),
                Some("lib/dan/m.py"),
            ),
            ("undeclared", &["lib"], None, None),
            (
                "setuptools",
                &["src2"],
                Some("[tool.setuptools.packages.find]\nwhere = [\"src2\"]"),
                Some("src2/dan/m.py"),
            ),
            (
                "ambiguous",
                &["lib", "v2"],
                Some("[tool.pytest.ini_options]\npythonpath = [\"lib\", \"v2\"]"),
                None,
            ),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("tests/unit/t.py", "");
            for dir in dirs {
                ctx.add_file(&format!("{dir}/dan/__init__.py"), "");
                ctx.add_file(&format!("{dir}/dan/m.py"), "");
            }
            if let Some(content) = config {
                ctx.add_disk_file("pyproject.toml", content);
            }
            let index = build_python_module_index(&ctx);
            assert_eq!(
                resolve_python_module("dan.m", "tests/unit/t.py", &index).as_deref(),
                expected,
                "{label}"
            );
        }
    }

    #[test]
    fn zit_local_and_non_project_service_reach() {
        // import-resolver.ts:700-724,930-944
        let i = index(&["app/use.py", "tests/use.py", "tests/fixture/pkg/__init__.py", "tests/fixture/pkg/m.py"], &["tests/fixture/pyproject.toml"]);
        assert_eq!(resolve_python_module("pkg.m", "app/use.py", &i), None);
        assert_eq!(resolve_python_module("pkg.m", "tests/use.py", &i).as_deref(), Some("tests/fixture/pkg/m.py"));
    }

    #[test]
    fn zit_package_enclosure_limits_service_reach() {
        // import-resolver.ts:703-707
        let i = index(&["outer/__init__.py", "outer/service/pkg/__init__.py", "outer/service/pkg/m.py", "outer/use.py", "outer/service/use.py"], &["outer/service/pyproject.toml"]);
        assert_eq!(resolve_python_module("pkg.m", "outer/use.py", &i), None);
        assert_eq!(resolve_python_module("pkg.m", "outer/service/use.py", &i).as_deref(), Some("outer/service/pkg/m.py"));
    }

    #[test]
    fn zit_service_that_is_a_package_reaches_only_itself() {
        // import-resolver.ts:704
        let i = index(&["svc/__init__.py", "svc/mod.py", "svc/use.py", "app/use.py"], &["svc/pyproject.toml"]);
        assert_eq!(resolve_python_module("mod", "app/use.py", &i), None);
        assert_eq!(resolve_python_module("mod", "svc/use.py", &i).as_deref(), Some("svc/mod.py"));
    }

    #[test]
    fn zit_src_service_root_and_setup_py() {
        // import-resolver.ts:725-735
        let i = index(&["app/use.py", "service/setup.py", "service/src/pkg/m.py"], &[]);
        assert_eq!(resolve_python_module("pkg.m", "app/use.py", &i).as_deref(), Some("service/src/pkg/m.py"));
    }

    #[test]
    fn zit_two_local_claims_on_one_root_keep_the_wider_reach() {
        // import-resolver.ts:714-724: `tests/svc` is claimed as the parent of the top package `x` (reach `tests/svc`) and
        // as a service under `tests/` (reach `tests`); the wider `tests` lets `tests/use.py` import from it.
        let i = index(&["tests/use.py", "tests/svc/x/__init__.py", "tests/svc/x/m.py"], &["tests/svc/pyproject.toml"]);
        assert_eq!(resolve_python_module("x.m", "tests/use.py", &i).as_deref(), Some("tests/svc/x/m.py"));
    }
}
