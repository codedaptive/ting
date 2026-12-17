// codechi:test rit
use super::is_python_outside_module_name;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:4961-4975; real import and binding readers are in this crate.
mod integration {
    use super::*;

    #[test]
    fn zit_outside_module_name_external_project_and_relative() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/a.py", "import requests\nfrom .local import Thing\nimport project\n");
        ctx.add_file("src/project.py", "");
        assert!(is_python_outside_module_name("requests", "src/a.py", &ctx));
        assert!(!is_python_outside_module_name("Thing", "src/a.py", &ctx));
        assert!(!is_python_outside_module_name("project", "src/a.py", &ctx));
        assert!(!is_python_outside_module_name("missing", "src/a.py", &ctx));
        assert!(!is_python_outside_module_name("requests.api", "src/a.py", &ctx));
    }

    #[test]
    fn zit_outside_module_name_rebinding_and_class_declaration_shadow_import() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "import requests\nrequests = wrapper\nimport external\nclass external: pass\n");
        ctx.add_node(node("external", NodeKind::Class, "external", "external", "a.py", Language::Python, 4));
        assert!(!is_python_outside_module_name("requests", "a.py", &ctx));
        assert!(!is_python_outside_module_name("external", "a.py", &ctx));
    }
}
