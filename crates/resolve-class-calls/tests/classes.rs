use resolve_base_model::context::MemoryContext;
use resolve_class_calls::ClassSearch;
use resolve_class_calls::{class_strategy_method, find_own_method, inherited_class_method, reachable_classes};
use resolve_language_fake::{call, graph_node, LocalNames};
use shared_model::{Language, NodeKind};

#[test]
fn own_method_wins_and_wrong_owners_are_ignored() {
    let lang = Language::Java;
    let rule = LocalNames(lang);
    let mut class = graph_node("box", "file", lang);
    class.kind = NodeKind::Class;
    class.name = "Box".into();
    class.qualified_name = "Box".into();
    let mut own = graph_node("own", "file", lang);
    own.name = "open".into();
    own.qualified_name = "Box::open".into();
    let mut ctx = MemoryContext::default();
    ctx.add_node(class.clone());
    let mut other = own.clone();
    other.id = "other".into();
    other.qualified_name = "Other::open".into();
    ctx.add_node(other);
    ctx.add_node(own);
    let search = ClassSearch { visible: &|_| true, supertypes: &|_| vec![] };
    let r = call("Box.open", lang);
    assert_eq!(reachable_classes("Box", &r, &ctx, &search), [class.clone()]);
    assert_eq!(find_own_method(&class, "open", &ctx, &rule, false).unwrap().id, "own");
    assert_eq!(class_strategy_method(&class, "open", &ctx, &rule, true, &search).unwrap().id, "own");
    assert!(class_strategy_method(&class, "missing", &ctx, &rule, false, &search).is_none());
    assert!(inherited_class_method(&[], "open", &ctx, &search).is_none());
    assert!(inherited_class_method(&[class], "open", &ctx, &search).is_none());
}

#[test]
fn inheritance_follows_visible_edges_and_stops_at_five() {
    let lang = Language::Java;
    let mut ctx = MemoryContext::default();
    let mut classes = vec![];
    for i in 0..=6 {
        let name = format!("C{i}");
        let mut class = graph_node(&name, "file", lang);
        class.kind = NodeKind::Class;
        class.name = name.clone();
        class.qualified_name = name;
        ctx.add_node(class.clone());
        classes.push(class);
    }
    let mut method = graph_node("target", "file", lang);
    method.qualified_name = "C6::run".into();
    ctx.add_node(method);
    let parents = |n: &shared_model::Node| {
        let depth = n.name[1..].parse::<usize>().unwrap();
        vec![n.name.clone(), format!("C{}", depth + 1)]
    };
    let search = ClassSearch { visible: &|_| false, supertypes: &parents };
    assert!(reachable_classes("C1", &call("C1.run", lang), &ctx, &search).is_empty());
    assert!(inherited_class_method(&classes[..1], "run", &ctx, &search).is_none());
    let found = class_strategy_method(&classes[1], "run", &ctx, &LocalNames(lang), false, &search);
    assert_eq!(found.unwrap().id, "target");
}

#[test]
fn component_methods_and_prototype_assignments_need_source_evidence() {
    use resolve_class_calls::{is_react_lifecycle_method, is_vue_component_method, js_file_assigns_member};
    let mut ctx = MemoryContext::default();
    let mut method = graph_node("render", "Box.vue", Language::Vue);
    assert!(is_vue_component_method(&method));
    method.file_path = "Panel.vue".into();
    assert!(!is_vue_component_method(&method));
    method.file_path = "panel.jsx".into();
    method.name = "render".into();
    method.qualified_name = "Box::render".into();
    method.start_line = 2;
    assert!(!is_react_lifecycle_method(&method, &ctx));
    let mut class = graph_node("box", "panel.jsx", Language::Jsx);
    class.name = "Box".into();
    class.kind = NodeKind::Class;
    class.end_line = 3;
    ctx.add_node(class);
    ctx.add_file("panel.jsx", "class Box extends React.PureComponent {
render() {}
}");
    assert!(is_react_lifecycle_method(&method, &ctx));
    assert!(!js_file_assigns_member("missing", "run", &ctx));
    ctx.add_file("lib.js", "Box.prototype.run = async function () {}");
    assert!(js_file_assigns_member("lib.js", "run", &ctx));
    assert!(!js_file_assigns_member("lib.js", "ru", &ctx));
}
