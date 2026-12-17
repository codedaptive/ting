// codechi:test rit
//! The fork's `extraction.test.ts` "Vue Extraction", the Vue cases of `sfc-component-owns-script.test.ts`, and
//! the extraction half of `vue-options-api.test.ts`, `vue-tsx-script.test.ts` and `vue-template-calls.test.ts`.

use std::collections::HashMap;

use super::extract_vue;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn component(r: &ExtractionResult) -> &Node {
    r.nodes.iter().find(|n| n.kind == NodeKind::Component).unwrap_or_else(|| panic!("component node"))
}

fn named<'a>(r: &'a ExtractionResult, kind: NodeKind, name: &str) -> Option<&'a Node> {
    r.nodes.iter().find(|n| n.kind == kind && n.name == name)
}

fn calls_from(r: &ExtractionResult, name: &str) -> Vec<String> {
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    r.unresolved_references.iter().filter(|x| x.reference_name == name && x.reference_kind == calls).map(|x| x.from_node_id.clone()).collect()
}

#[test]
fn the_component_and_its_script_symbols() {
    let r = extract_vue("HelloWorld.vue", "<template>\n  <div>{{ message }}</div>\n</template>\n\n<script>\nexport default {\n  data() {\n    return { message: 'Hello' };\n  }\n}\n</script>\n");
    let c = component(&r);
    assert_eq!((c.name.as_str(), c.language, c.is_exported), ("HelloWorld", Language::Vue, Some(true)));
    let r = extract_vue("Button.vue", "<template>\n  <button @click=\"handleClick\">Click</button>\n</template>\n\n<script>\nfunction handleClick() {\n  console.log('clicked');\n}\n\nconst count = 0;\n</script>\n");
    assert_eq!(named(&r, NodeKind::Function, "handleClick").map(|n| n.language), Some(Language::Vue));
    let r = extract_vue("Counter.vue", "<template>\n  <div>{{ count }}</div>\n</template>\n\n<script setup lang=\"ts\">\nimport { ref } from 'vue';\n\nconst count = ref(0);\n\nfunction increment(): void {\n  count.value++;\n}\n</script>\n");
    assert!(named(&r, NodeKind::Function, "increment").is_some());
    assert!(r.nodes.iter().all(|n| n.language == Language::Vue));
}

#[test]
fn script_setup_calls_and_template_calls_are_the_component_s_lf_and_crlf() {
    let r = extract_vue("Issue425Setup.vue", "<template>\n  <div>{{ token }}</div>\n</template>\n\n<script setup lang=\"ts\">\nimport { getTokenMp } from './api/upload';\n\nconst token = getTokenMp();\n</script>\n");
    assert!(!calls_from(&r, "getTokenMp").is_empty());
    let lf = "<template>\n  <NuxtLink :to=\"useBar(link.location)\">{{ useBar(link) }}</NuxtLink>\n  <li v-for=\"item in items\" @click=\"item.open()\">{{ label(item) }}</li>\n</template>\n\n<script setup lang=\"ts\">\nconst { a } = useFoo(1)\nconst [b] = useFoo(2)\n</script>\n";
    for source in [lf.to_string(), lf.replace('\n', "\r\n")] {
        let r = extract_vue("Card.vue", &source);
        let id = component(&r).id.clone();
        let calls = ReferenceKind::Edge(EdgeKind::Calls);
        let mut got: Vec<String> = r
            .unresolved_references
            .iter()
            .filter(|x| x.reference_kind == calls)
            .map(|x| format!("{}:{}@{}", if x.from_node_id == id { "component" } else { &x.from_node_id }, x.reference_name, x.line))
            .collect();
        got.sort();
        assert_eq!(got, ["component:label@3", "component:useBar@2", "component:useBar@2", "component:useFoo@7", "component:useFoo@8"]);
    }
}

#[test]
fn options_api_methods_own_their_calls_and_template_handlers_reach_them() {
    let r = extract_vue("Issue425Options.vue", "<template>\n  <button @click=\"save\">Save</button>\n</template>\n\n<script>\nimport { getTokenMp } from './api/upload';\n\nexport default {\n  methods: {\n    save() {\n      return getTokenMp();\n    }\n  },\n  setup() {\n    return getTokenMp();\n  }\n}\n</script>\n");
    assert_eq!(calls_from(&r, "getTokenMp").len(), 2);
    let src = "<template>\n  <p>{{ total(items) }}</p>\n  <button @click=\"submit(form)\">send</button>\n</template>\n\n<script>\nexport default {\n  methods: {\n    total(items) { return items.length },\n    submit(form) { return form }\n  }\n}\n</script>\n";
    let r = extract_vue("components/Options.vue", src);
    let methods: HashMap<&str, &str> = r.nodes.iter().filter(|n| n.kind == NodeKind::Method).map(|n| (n.id.as_str(), n.name.as_str())).collect();
    let id = component(&r).id.clone();
    let mut edges: Vec<String> = r
        .edges
        .iter()
        .filter(|e| e.source == id && e.kind == EdgeKind::Calls)
        .map(|e| format!("{}:{:?}", methods.get(e.target.as_str()).copied().unwrap_or("?"), e.line))
        .collect();
    edges.sort();
    assert_eq!(edges, ["submit:Some(3)", "total:Some(2)"]);
    assert_eq!(named(&r, NodeKind::Method, "total").map(|n| n.qualified_name.as_str()), Some("Options::total"));
}

#[test]
fn template_component_usages_and_a_template_only_file() {
    let r = extract_vue("Host.vue", "<template>\n  <div class=\"wrap\">\n    <UserCard :user=\"u\" />\n    <my-button>Click</my-button>\n    <Transition><span>x</span></Transition>\n  </div>\n</template>\n\n<script setup lang=\"ts\">\nimport UserCard from './UserCard.vue';\nimport MyButton from './MyButton.vue';\n</script>\n");
    let refs = ReferenceKind::Edge(EdgeKind::References);
    let names: Vec<&str> = r.unresolved_references.iter().filter(|x| x.reference_kind == refs).map(|x| x.reference_name.as_str()).collect();
    assert!(names.contains(&"UserCard") && names.contains(&"MyButton"));
    assert!(!names.iter().any(|n| ["Transition", "Div", "Span"].contains(n)));
    let r = extract_vue("Static.vue", "<template>\n  <div>Static content</div>\n</template>\n");
    let mut kinds: Vec<&str> = r.nodes.iter().map(|n| n.kind.as_str()).collect();
    kinds.sort();
    assert_eq!(kinds, ["component", "file"]);
    let id = component(&r).id.clone();
    assert!(r.edges.iter().any(|e| e.source == "file:Static.vue" && e.target == id && e.kind == EdgeKind::Contains));
}

#[test]
fn both_script_blocks_and_containment() {
    let r = extract_vue("DualScript.vue", "<template>\n  <div>{{ msg }}</div>\n</template>\n\n<script>\nexport default {\n  name: 'DualScript'\n}\n</script>\n\n<script setup>\nconst msg = 'hello';\n\nfunction greet() {\n  return msg;\n}\n</script>\n");
    assert!(named(&r, NodeKind::Function, "greet").is_some());
    let r = extract_vue("Contained.vue", "<template>\n  <div>{{ value }}</div>\n</template>\n\n<script setup lang=\"ts\">\nconst value = 42;\n</script>\n");
    let id = component(&r).id.clone();
    assert!(r.edges.iter().any(|e| e.source == id && e.kind == EdgeKind::Contains));
}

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
