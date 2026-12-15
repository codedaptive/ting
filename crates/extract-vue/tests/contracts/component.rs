//! The fork's `extraction.test.ts` "Vue Extraction", the Vue cases of `sfc-component-owns-script.test.ts`, and
//! the extraction half of `vue-options-api.test.ts`, `vue-tsx-script.test.ts` and `vue-template-calls.test.ts`.

use std::collections::HashMap;

use extract_vue::extract_vue;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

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

mod ownership;

#[test]
fn incomplete_options_do_not_create_partial_methods() {
    for options in ["{ methods: { save() {} }", "{ methods: { save() {} }, label: 'open }"] {
        let source = format!("<script>export default {options}</script>");
        let result = extract_vue("Edit.vue", &source);
        assert!(named(&result, NodeKind::Method, "save").is_none());
        assert!(!result.errors.is_empty());
    }
}

#[test]
fn reads_define_component_vue_extend_and_vue_component_and_nothing_without_an_options_object() {
    for (script, method) in [
        ("export default defineComponent({ setup() { return {} } })", Some("setup")),
        ("export default Vue.extend({ methods: { go() {} } })", Some("go")),
        ("export default Vue.component('x-btn', { methods: { tap() {} } })", Some("tap")),
        ("const x = { methods: { go() {} } }\nexport default x", None),
    ] {
        let result = extract_vue("Button.vue", &format!("<script>{script}</script>"));
        let methods: Vec<_> = result.nodes.iter()
            .filter(|n| n.kind == NodeKind::Method)
            .map(|n| n.name.as_str())
            .collect();
        assert_eq!(methods, method.as_slice(), "{script}");
    }
}
