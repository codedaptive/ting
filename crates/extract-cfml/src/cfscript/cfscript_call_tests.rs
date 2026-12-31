// codechi:test zut
//! The calls cfscript names its own way, through the shared walker (so these are zone integration tests).

mod integration {
    use super::super::test_support::{refs, run};
    use ::shared::{EdgeKind, NodeKind};

    #[test]
    fn zit_cfinclude_call_is_an_import_and_never_a_call() {
        let result = run("p.cfs", "function f() {\n cfinclude(\"bare.cfm\");\n cfinclude(template=v);\n}\n");
        assert_eq!(refs(&result, EdgeKind::Imports), vec![("bare.cfm", 2)]);
        assert!(refs(&result, EdgeKind::Calls).is_empty());
        assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Import).count(), 1);
    }

    #[test]
    fn zit_create_object_component_instantiates_and_other_types_stay_calls() {
        let result = run("p.cfs", "function f() {\n createObject(\"component\", \"a.B\");\n createObject(\"java\", \"j.K\");\n}\n");
        assert_eq!(refs(&result, EdgeKind::Instantiates), vec![("a.B", 2)]);
        assert_eq!(refs(&result, EdgeKind::Calls), vec![("createObject", 3)]);
    }

    #[test]
    fn zit_calls_on_constructed_components_and_scope_fields_keep_their_receivers() {
        let source = "function f() {\n createObject(\"a.B\").init();\n variables.svc.save(1);\n ARGUMENTS.repo.load();\n this.a.b.c();\n svc.run();\n}\n";
        let result = run("p.cfs", source);
        let calls = refs(&result, EdgeKind::Calls);
        assert!(calls.contains(&("a.B().init", 2)), "{calls:?}");
        assert!(calls.contains(&("variables.svc.save", 3)), "{calls:?}");
        assert!(calls.contains(&("ARGUMENTS.repo.load", 4)), "{calls:?}");
        assert!(calls.contains(&("c", 5)), "a scope chain longer than one field stays bare: {calls:?}");
        assert!(calls.contains(&("svc.run", 6)), "{calls:?}");
    }
}
