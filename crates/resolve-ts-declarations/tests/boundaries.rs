use resolve_base_model::context::MemoryContext;
use resolve_language_fake::{call, graph_node};
use resolve_ts_declarations::*;
use shared_model::{Language, NodeKind};

#[test]
fn class_heads() {
    let mut ctx = MemoryContext::default();
    let mut cls = graph_node("c", "a.ts", Language::Typescript);
    cls.name = "Box".into();
    cls.kind = NodeKind::Class;
    let mut method = graph_node("m", "a.ts", cls.language);
    assert!(is_ts_class_member(&method, &cls));
    method.end_line = 2;
    assert!(!is_ts_class_member(&method, &cls));
    method.end_line = 1;
    method.qualified_name = "Other::run".into();
    assert!(!is_ts_class_member(&method, &cls));
    assert_eq!(ts_head_supertypes(&cls, &ctx), Some(vec![]));
    ctx.add_file("a.ts", "class Box<T extends U> extends api.Base<T> implements Read, Write {}");
    assert_eq!(ts_head_supertypes(&cls, &ctx).unwrap(), ["api.Base", "Read", "Write"]);
    ctx.add_file("a.ts", "class Box extends mixin(Base) {}");
    assert_eq!(ts_head_supertypes(&cls, &ctx), None);
}

#[test]
fn field_at_limit() {
    let mut ctx = MemoryContext::default();
    let r = call("child", Language::Typescript);
    let mut cls = graph_node("box", "a.ts", r.language);
    cls.kind = NodeKind::Class;
    cls.name = "Box".into();
    cls.start_line = 2;
    cls.end_line = 4;
    ctx.add_file("a.ts", "import { Base } from 'outside';\nclass Box {\n child: Service;\n}");
    let imports = Default::default();
    assert_eq!(ts_imported_node("No", &cls, &r, &ctx, &imports), None);
    assert_eq!(ts_imported_node("Base", &cls, &r, &ctx, &imports), Some(None));
    let memo = Default::default();
    let field = |name: &str, mut reading| {
        ts_field_line_through_bases(&cls, name, &r, &ctx, &imports, &memo, TS_BASE_WALK_DEPTH, &mut reading)
    };
    assert!(field("missing", Default::default()).is_none());
    assert!(field("child", [(cls.id.clone(), "child".into())].into()).is_none());
    let (line, owner) = field("child", Default::default()).unwrap();
    assert_eq!(line.type_name, "Service");
    assert_eq!(owner, cls);
}
