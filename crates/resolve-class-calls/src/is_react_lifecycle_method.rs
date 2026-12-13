//! `is_react_lifecycle_method`: is a method one React calls on a class component itself?

use std::sync::LazyLock;

use regex::Regex;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// The methods React calls on a class component (fork `REACT_LIFECYCLE_METHODS`, name-matcher.ts:25582-25586).
const REACT_LIFECYCLE_METHODS: [&str; 13] = [
    "render",
    "componentDidMount",
    "componentDidUpdate",
    "componentWillUnmount",
    "shouldComponentUpdate",
    "getSnapshotBeforeUpdate",
    "componentDidCatch",
    "componentWillMount",
    "componentWillReceiveProps",
    "componentWillUpdate",
    "UNSAFE_componentWillMount",
    "UNSAFE_componentWillReceiveProps",
    "UNSAFE_componentWillUpdate",
];

/// A class head extending React's or Preact's `Component` or `PureComponent` (name-matcher.ts:25605), its word
/// boundaries ASCII as in JS.
static EXTENDS_COMPONENT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)extends\s+(?:React\s*\.\s*)?(?:Pure)?Component(?-u:\b)").ok()
});

/// Whether `n` is a lifecycle method (`render`, `componentDidMount`, …) of a class that extends `Component` or
/// `PureComponent` (fork `isReactLifecycleMethod`, name-matcher.ts:25594-25609). The class is the one in the method's
/// file named as its owner (the last `::` segment before the method's own) that encloses it; its head is its first
/// line and up to three more, none past the method's own line, cut at the first `{`. React calls these itself,
/// so a by-name guess never takes one (#2589: react-dom's `root.render(<App />)` is no error boundary's `render`). The
/// fork memoizes the answer per context and node; the memo changes no answer, so the head is read on each ask.
pub fn is_react_lifecycle_method(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    if n.kind != NodeKind::Method || !REACT_LIFECYCLE_METHODS.contains(&n.name.as_str()) {
        return false;
    }
    let Some(owner_name) = n
        .qualified_name
        .rsplit_once("::")
        .and_then(|(path, _)| path.rsplit("::").next())
        .filter(|owner| !owner.is_empty())
    else {
        return false;
    };
    let Some(owner) = ctx.get_nodes_in_file(&n.file_path).into_iter().find(|c| {
        c.kind == NodeKind::Class && c.name == owner_name && c.start_line <= n.start_line && c.end_line >= n.end_line
    }) else {
        return false;
    };
    let text = ctx.read_file(&n.file_path).unwrap_or_default();
    let first = owner.start_line.saturating_sub(1) as usize;
    let end = (owner.start_line + 3).min(n.start_line) as usize;
    let head = text
        .lines()
        .skip(first)
        .take(end.saturating_sub(first))
        .collect::<Vec<_>>()
        .join(" ");
    let head = head.split('{').next().unwrap_or("");
    EXTENDS_COMPONENT.as_ref().is_some_and(|re| re.is_match(head))
}
