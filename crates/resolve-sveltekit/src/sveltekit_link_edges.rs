//! SvelteKit `<a href>` links to the pages they open (4fdda779 sveltekit-synthesizer.ts:47-118).

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::{Captures, NoExpand, Regex};

use resolve_framework_route_table::{HrefDestination, RouteTable, destinations_for_href, routes_for_file};
use resolve_framework_href::{HOLE, HrefLiteral, read_string_at, to_href};
use resolve_framework_sveltekit_router::sveltekit_table;
use resolve_synthesis_graph::{SynthesisGraph, enclosing_fn, make_line_at};
use ::resolve_base_model::context::ResolutionContext;
use ::shared_files::is_test_path;
use ::shared_model::{Edge, EdgeKind, Node, Provenance};

/// `<a … href=…`, the attribute anywhere in the tag, quoted or bound (:50). `(?-u:\b)` is JavaScript's ASCII word
/// boundary.
static LINK_TAG: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r#"<a(?-u:\b)([^>]*?)(?-u:\b)href\s*=\s*(?:"([^"]*)"|'([^']*)'|\{\s*)"#)
});

/// A Svelte `{expr}` inside a quoted attribute: an interpolation, so it becomes a hole (:82-87).
static INTERPOLATION: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"\{[^}]*\}"));

/// Links a single component may carry before it is a navigation menu, not a decision (:53).
const MAX_LINKS_PER_COMPONENT: usize = 24;

/// One `navigates` edge from the component holding each `<a href>` in an indexed, non-test `.svelte` file to every
/// page its in-site href names, in file and source order. Each component-page pair is drawn once, and a component
/// draws at most [`MAX_LINKS_PER_COMPONENT`] (sveltekit-synthesizer.ts:56-118).
pub fn sveltekit_link_edges(_graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let table = sveltekit_table(ctx);
    let mut links = Links::default();
    for file in ctx.get_all_files() {
        if !file.ends_with(".svelte") || is_test_path(&file) {
            continue;
        }
        let Some(routes) = routes_for_file(&table, &file).filter(|routes| !routes.exact.is_empty()) else {
            continue;
        };
        let Some(source) = ctx.read_file(&file).filter(|source| source.contains("href")) else {
            continue;
        };
        links.scan(&file, &source, &ctx.get_nodes_in_file(&file), routes);
    }
    links.edges
}

/// The edges drawn so far, the component-page pairs they cover and each component's link count (:58-60).
#[derive(Default)]
struct Links {
    edges: Vec<Edge>,
    seen: HashSet<String>,
    per_component: HashMap<String, usize>,
}

impl Links {
    /// Every `LINK_TAG` match of `source`, non-overlapping, each search from the end of the last match, as the fork's
    /// global regex scans (:72-117).
    fn scan(&mut self, file: &str, source: &str, nodes: &[Node], routes: &RouteTable) {
        let Some(link_tag) = LINK_TAG.as_ref().ok() else {
            return;
        };
        let line_of = make_line_at(source, 1);
        for caps in link_tag.captures_iter(source) {
            let Some((start, href)) = link_href(source, &caps) else {
                continue;
            };
            let line = line_of(start);
            let Some(component) = enclosing_fn(nodes, line) else {
                continue;
            };
            for destination in destinations_for_href(&href, routes) {
                self.add(component, destination, file, line);
            }
        }
    }

    /// The counter rises BEFORE the cap check, and a destination over the cap is not marked seen (:94-100).
    fn add(&mut self, component: &Node, destination: HrefDestination, file: &str, line: u32) {
        let key = format!("{}>{}", component.id, destination.node.id);
        if self.seen.contains(&key) {
            return;
        }
        let count = self.per_component.entry(component.id.clone()).or_default();
        *count += 1;
        if *count > MAX_LINKS_PER_COMPONENT {
            return;
        }
        self.seen.insert(key);
        self.edges.push(Edge {
            source: component.id.clone(),
            target: destination.node.id,
            kind: EdgeKind::Navigates,
            line: Some(line),
            column: None,
            provenance: Some(Provenance::Heuristic),
            metadata: Some(serde_json::Map::from_iter([
                ("synthesizedBy".into(), "sveltekit-link".into()),
                ("href".into(), destination.href.display.into()),
                ("navMethod".into(), "a".into()),
                ("registeredAt".into(), format!("{file}:{line}").into()),
            ])),
        });
    }
}

/// The match's start byte and the in-site href it names: the quoted literal, or for `href={` the string or template
/// starting at the byte after the match. An href not starting `/` (external, `#hash`) is a link out of the site, not a
/// transition (:74-88).
fn link_href(source: &str, caps: &Captures) -> Option<(usize, HrefLiteral)> {
    let whole = caps.get(0)?;
    let literal = match caps.get(2).or_else(|| caps.get(3)) {
        Some(quoted) => quoted.as_str().to_string(),
        None => read_string_at(source, whole.end())?,
    };
    if !literal.starts_with('/') {
        return None;
    }
    let holed = INTERPOLATION.as_ref().ok()?.replace_all(&literal, NoExpand(HOLE));
    Some((whole.start(), to_href(Some(&holed))?))
}
