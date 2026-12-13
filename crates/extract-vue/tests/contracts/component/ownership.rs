use super::*;

fn component_id(r: &ExtractionResult) -> String {
    component(r).id.clone()
}

#[test]
fn a_file_holding_the_component_holding_the_script_one_parent_each() {
    let src = "<template><button @click=\"load\">Load</button></template>\n<script setup lang=\"ts\">\nimport { useFetch } from '#app';\nconst data = useFetch('/api/items');\nfunction load() {\n  return data;\n}\n</script>\n";
    let r = extract_vue("pages/index.vue", src);
    let file = &r.nodes[0];
    assert_eq!((file.id.as_str(), file.start_line, file.end_line), ("file:pages/index.vue", 1, 9));
    let mut parents: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    for e in r.edges.iter().filter(|e| e.kind == EdgeKind::Contains) {
        parents.entry(e.target.as_str()).or_default().push(e.source.as_str());
    }
    let id = component_id(&r);
    assert_eq!(parents.get(id.as_str()), Some(&vec![file.id.as_str()]));
    assert_eq!(parents.get(file.id.as_str()), None);
    let load = r.nodes.iter().find(|n| n.name == "load").map(|n| n.id.as_str()).unwrap_or_default();
    assert_eq!(parents.get(load), Some(&vec![id.as_str()]));
    assert!(parents.values().all(|list| list.len() == 1));
}

#[test]
fn script_setup_calls_go_to_the_component_imports_and_plain_script_calls_to_the_file() {
    let r = extract_vue("pages/index.vue", "<template><div /></template>\n<script setup lang=\"ts\">\nimport { useFetch } from '#app';\nconst data = useFetch('/api/items');\n</script>\n");
    assert_eq!(calls_from(&r, "useFetch").iter().filter(|id| id.starts_with("component:")).count(), 1);
    let imports = ReferenceKind::Edge(EdgeKind::Imports);
    assert!(r.unresolved_references.iter().filter(|x| x.reference_kind == imports).all(|x| x.from_node_id == "file:pages/index.vue"));
    let r = extract_vue("src/Widget.vue", "<template><div /></template>\n<script>\nregisterWidget('widget');\nexport default { name: 'Widget' };\n</script>\n");
    assert_eq!(calls_from(&r, "registerWidget"), ["file:src/Widget.vue"]);
}

#[test]
fn a_tsx_script_keeps_its_types_and_the_calls_inside_its_jsx() {
    let card = "<script lang=\"tsx\">\nimport { defineComponent } from 'vue';\ninterface Props { label: string }\nfunction renderLabel(p: Props) {\n  return <span class=\"label\">{p.label}</span>;\n}\nexport default defineComponent({\n  props: { label: String },\n  setup(props) {\n    const helper = (x: number): number => x * 2;\n    return () => <div onClick={() => helper(1)}>{renderLabel(props as Props)}</div>;\n  },\n});\n</script>\n";
    let r = extract_vue("src/Card.vue", card);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert!(r.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Props"));
    assert!(r.nodes.iter().any(|n| n.kind == NodeKind::Property && n.qualified_name == "Props::label"));
    let setup = r.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "setup").map(|n| n.id.clone());
    assert!(setup.is_some());
    let from_setup: Vec<&str> =
        r.unresolved_references.iter().filter(|x| Some(&x.from_node_id) == setup.as_ref()).map(|x| x.reference_name.as_str()).collect();
    assert!(from_setup.contains(&"helper") && from_setup.contains(&"renderLabel"), "{from_setup:?}");
    let title = extract_vue("src/Title.vue", "<template><h1>{{ title }}</h1></template>\n<script setup lang=\"tsx\">\nwithDefaults(defineProps<{ title?: string }>(), { title: 'Hello' });\n</script>\n");
    assert!(title.errors.is_empty());
    let plain = extract_vue("src/Plain.vue", "<template><p>{{ n }}</p></template>\n<script setup lang=\"ts\">\ninterface Count { n: number }\nconst count: Count = { n: 1 };\nconst n = count.n;\n</script>\n");
    assert!(plain.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Count"));
    let legacy = extract_vue("src/Legacy.vue", "<template><p>{{ total }}</p></template>\n<script>\nexport default { computed: { total() { return sum(1, 2); } } };\nfunction sum(a, b) { return a + b; }\n</script>\n");
    assert!(legacy.nodes.iter().any(|n| n.kind == NodeKind::Function && n.name == "sum"));
}

#[test]
fn a_self_closing_script_src_leaves_the_markup_after_it_out_and_the_setup_block_whole() {
    let src = "<template><div>{{ n }}</div></template>\n<script src=\"./legacy.js\" />\n<p>{{ stray(1) }}</p>\n<script setup>\nconst n = useCount()\nfunction greet() {\n  return n\n}\n</script>\n";
    let r = extract_vue("src/Legacy.vue", src);
    let greet = named(&r, NodeKind::Function, "greet").map(|n| (n.start_line, n.end_line));
    assert_eq!(greet, Some((6, 8)));
    assert_eq!(calls_from(&r, "useCount"), [component_id(&r)], "the `<script setup>` block's call is the component's");
    let refs: Vec<(&str, u32)> = r.unresolved_references.iter().map(|x| (x.reference_name.as_str(), x.line)).collect();
    assert!(refs.iter().all(|&(name, line)| name != "stray" && line >= 5), "{refs:?}");
}
