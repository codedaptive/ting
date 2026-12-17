// codechi:test rit
mod integration {
    use crate::driver::ReferenceResolver;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::{node, uref};
    use ::shared::{EdgeKind, Language, Node, NodeKind};

    fn objc(kind: NodeKind, name: &str, file: &str, line: u32) -> Node {
        node(&format!("{}:{file}:{name}:{line}", kind.as_str()), kind, name, name, file, Language::Objc, line)
    }

    fn target(ctx: &MemoryContext, from: &Node, name: &str) -> Option<String> {
        let r = uref(&from.id, name, EdgeKind::References.into(), &from.file_path, Language::Objc, 2);
        ReferenceResolver::new(ctx).resolve_one(&r).map(|found| found.target_node_id)
    }

    fn holder_context() -> (MemoryContext, Node) {
        let mut ctx = MemoryContext::default();
        // The fork's `typedef struct pause_event { int paused; } pause_event;` is one struct node
        // (objc-member-type-refs.test.ts:58, :92-93).
        ctx.add_file("Types.h", "typedef struct pause_event { int paused; } pause_event;\n\nvoid helper(void);\nint counter;\n");
        ctx.add_file("Holder.h", "#import \"Types.h\"\nstruct holder { helper *a; counter *b; pause_event c; };\n");
        let holder = objc(NodeKind::Struct, "holder", "Holder.h", 2);
        ctx.add_node(holder.clone());
        ctx.add_node(objc(NodeKind::Struct, "pause_event", "Types.h", 1));
        ctx.add_node(objc(NodeKind::Function, "helper", "Types.h", 3));
        ctx.add_node(objc(NodeKind::Variable, "counter", "Types.h", 4));
        (ctx, holder)
    }

    #[test]
    fn zit_objc_declared_type_refs_excludes_function() {
        let (ctx, holder) = holder_context();
        assert_eq!(target(&ctx, &holder, "helper"), None);
    }

    #[test]
    fn zit_objc_declared_type_refs_excludes_variable() {
        let (ctx, holder) = holder_context();
        assert_eq!(target(&ctx, &holder, "counter"), None);
    }

    #[test]
    fn zit_objc_declared_type_refs_keeps_the_struct() {
        let (ctx, holder) = holder_context();
        assert_eq!(target(&ctx, &holder, "pause_event").as_deref(), Some("struct:Types.h:pause_event:1"));
    }

    #[test]
    fn zit_objc_declared_type_refs_prefers_header_to_other_implementation() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Types.h", "@interface NSString\n@end\n");
        ctx.add_file("One.m", "@implementation NSString\n@end\n");
        ctx.add_file("Two.m", "#import \"Types.h\"\nstruct other { NSString *s; };\n");
        let other = objc(NodeKind::Struct, "other", "Two.m", 2);
        ctx.add_node(other.clone());
        ctx.add_node(objc(NodeKind::Class, "NSString", "One.m", 1));
        ctx.add_node(objc(NodeKind::Class, "NSString", "Types.h", 1));
        assert_eq!(target(&ctx, &other, "NSString").as_deref(), Some("class:Types.h:NSString:1"));
    }

    #[test]
    fn zit_objc_declared_type_refs_prefers_own_header_to_categories() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Holder.h", "#import \"Widget.h\"\nstruct holder { Widget *w; };\n");
        ctx.add_file("Widget.h", "@interface Widget\n@end\n");
        ctx.add_file("Widget+Extra.h", "@interface Widget (Extra)\n@end\n");
        ctx.add_file("Aaa.h", "@interface Widget (Aaa)\n@end\n");
        let holder = objc(NodeKind::Struct, "holder", "Holder.h", 2);
        ctx.add_node(holder.clone());
        ctx.add_node(objc(NodeKind::Class, "Widget", "Aaa.h", 1));
        ctx.add_node(objc(NodeKind::Class, "Widget", "Widget+Extra.h", 1));
        ctx.add_node(objc(NodeKind::Class, "Widget", "Widget.h", 1));
        assert_eq!(target(&ctx, &holder, "Widget").as_deref(), Some("class:Widget.h:Widget:1"));
    }

    #[test]
    fn zit_objc_declared_type_refs_guard_function_reference() {
        let (mut ctx, _) = holder_context();
        let caller = objc(NodeKind::Function, "caller", "Holder.h", 3);
        ctx.add_node(caller.clone());
        assert_eq!(target(&ctx, &caller, "helper").as_deref(), Some("function:Types.h:helper:3"));
    }
}
