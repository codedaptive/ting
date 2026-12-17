// codechi:test zut
//! `visit_class_implementation` needs a walker context, so these run it through the walker (zit_).

mod integration {
    use super::super::test_support::run;
    use ::shared::{EdgeKind, NodeKind};

    // objc.ts visitNode: the implementation reuses the interface's class, and its methods belong to it.
    #[test]
    fn zit_an_implementation_walks_under_its_interfaces_class() {
        let result = run("W.m", "@interface W : NSObject\n@end\n@implementation W\n- (void)go {}\n@end\n");
        let classes: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Class).collect();
        assert_eq!(classes.len(), 1);
        assert_eq!((classes[0].name.as_str(), classes[0].start_line), ("W", 1));
        let go = result.nodes.iter().find(|n| n.name == "go").unwrap();
        assert_eq!((go.kind, go.qualified_name.as_str()), (NodeKind::Method, "W::go"));
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == classes[0].id && e.target == go.id));
    }

    // objc.ts visitNode: with no interface in the file, the implementation mints the class at its own lines.
    #[test]
    fn zit_an_implementation_without_an_interface_mints_its_class() {
        let result = run("W.m", "#import \"W.h\"\n@implementation W\n- (void)go {}\n@end\n");
        let class = result.nodes.iter().find(|n| n.kind == NodeKind::Class).unwrap();
        assert_eq!((class.name.as_str(), class.start_line, class.end_line), ("W", 2, 4));
        assert!(result.nodes.iter().any(|n| n.qualified_name == "W::go" && n.kind == NodeKind::Method));
    }
}
