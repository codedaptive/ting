// codechi:test rit
//! Lifecycle methods React calls on a class component itself.

use super::is_react_lifecycle_method::is_react_lifecycle_method;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// A file whose class `App` spans lines 1-6 and declares `name` on line `at`.
fn lifecycle(text: &str, name: &str, at: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App.jsx", text);
    let mut class = node("App", NodeKind::Class, "App", "App", "App.jsx", Language::Jsx, 1);
    class.end_line = 6;
    ctx.add_node(class);
    let mut method: Node = node("m", NodeKind::Method, name, &format!("App::{name}"), "App.jsx", Language::Jsx, at);
    method.end_line = at;
    ctx.add_node(method.clone());
    is_react_lifecycle_method(&method, &ctx)
}

#[test]
fn zut_a_lifecycle_method_of_a_component_class_is_reacts() {
    // name-matcher.ts:25582-25586 and :25605: `extends [React.](Pure)Component` in the class head.
    assert!(lifecycle("class App extends React.Component {\n  render() {}\n}\n", "render", 2));
    assert!(lifecycle("class App extends PureComponent {\n  componentDidMount() {}\n}\n", "componentDidMount", 2));
    assert!(lifecycle("class App\n  extends React . Component\n{\n  UNSAFE_componentWillUpdate() {}\n}\n", "UNSAFE_componentWillUpdate", 4));
}

#[test]
fn zut_other_names_and_plain_classes_are_not() {
    assert!(!lifecycle("class App extends React.Component {\n  handleClick() {}\n}\n", "handleClick", 2));
    assert!(!lifecycle("class App extends Base {\n  render() {}\n}\n", "render", 2));
    assert!(!lifecycle("class App extends ComponentBase {\n  render() {}\n}\n", "render", 2));
}

#[test]
fn zut_the_head_ends_at_the_first_brace_and_four_lines() {
    // name-matcher.ts:25604: from the class's first line, at most four lines, cut at `{`.
    assert!(!lifecycle("class App { x = 'extends Component' ;\n  render() {}\n}\n", "render", 2));
    assert!(lifecycle("class App\n\n\n  extends Component {\n  render() {}\n}\n", "render", 5));
    assert!(!lifecycle("class App\n\n\n\n  extends Component {\n  render() {}\n}\n", "render", 6));
}

#[test]
fn zut_no_enclosing_owner_class_means_no() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App.jsx", "class App extends React.Component {\n  render() {}\n}\n");
    let mut method = node("m", NodeKind::Method, "render", "Other::render", "App.jsx", Language::Jsx, 2);
    method.end_line = 2;
    let mut class = node("App", NodeKind::Class, "App", "App", "App.jsx", Language::Jsx, 1);
    class.end_line = 3;
    ctx.add_node(class);
    assert!(!is_react_lifecycle_method(&method, &ctx));
}
