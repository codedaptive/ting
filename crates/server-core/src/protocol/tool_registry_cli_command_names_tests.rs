// codechi:test zit
use super::tool_registry_register_cli_command_tests::Labelled;
use super::ToolRegistry;

mod integration {
    use super::*;

    #[test]
    fn zit_cli_command_names_lists_each_registered_name_once_in_registration_order() {
        // (case, names registered in order, names listed)
        let rows: [(&str, &[&'static str], &[&'static str]); 3] = [
            ("none", &[], &[]),
            ("in order", &["callers", "files", "prompt-hook"], &["callers", "files", "prompt-hook"]),
            ("a replaced name keeps its place", &["callers", "files", "callers"], &["callers", "files"]),
        ];
        for (case, registered, listed) in rows {
            let mut registry = ToolRegistry::new();
            for &name in registered {
                registry.register_cli_command(name, Box::new(Labelled(name)));
            }
            assert_eq!(registry.cli_command_names(), listed, "{case}");
        }
    }
}
