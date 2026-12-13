//! JS-family interface-impl dispatch on real indexed fixtures (`support::synth_index`).
//! Ports override-dispatch cases from fork 4fdda779's js-static-override-dispatch.test.ts and
//! jsx-override-dispatch.test.ts; also checks stored edge tags.

use std::path::Path;

use ::shared_model::{EdgeKind, Node, Provenance};

use super::support::synth_index::{metadata_json, SynthIndex};

// js-static-override-dispatch.test.ts:136-157; Java is omitted because it is not JS-family.
const CLASSES: &str = "class B { s() {} }\n\
class A extends B { static s() {} }\n\
class StaticBase { static t() {} }\n\
class InstanceDerived extends StaticBase { t() {} }\n\
class SB { static make() {} }\n\
class SD extends SB { static make() {} }\n\
class IB { go() {} }\n\
class ID extends IB { go() {} }\n\
class Mixed { static m() {} m() {} }\n\
class StaticOnly extends Mixed { static m() {} }\n\
class InstanceOnly extends Mixed { m() {} }\n\
class Both extends IB { static go() {} go() {} }\n\
class FieldBase { run = () => {}; static start = () => {}; }\n\
class FieldDerived extends FieldBase { static run = () => {}; start = () => {}; }\n";
const SHAPES: &str = "export interface Shape { area(): number }\nexport class Square implements Shape { static area(): number { return 0; } }\nexport class Circle implements Shape { area(): number { return 1; } }\n";
const WIDGETS: &str = "export class Widget { render() { return null; } static create() { return 1; } }\nexport class Button extends Widget { render() { return null; } static create() { return 2; } }\nexport class Toggle extends Widget { static render() { return null; } }\n";

fn label(node: &Node, file: &str) -> String {
    let prefix = if node.is_static == Some(true) { "static " } else { "" };
    let suffix = if node.file_path == file {
        String::new()
    } else {
        format!(" ({})", Path::new(&node.file_path).file_name().unwrap().to_string_lossy())
    };
    format!("{prefix}{}{suffix}", node.qualified_name)
}

// On failure, show stored nodes and their links so missing relationships and static flags are visible.
fn assert_overrides(index: &SynthIndex, file: &str, files: &[&str], expected: &[&str]) {
    let mut actual = Vec::new();
    let mut graph = Vec::new();
    for path in files {
        for node in index.store().nodes_by_file(path).unwrap() {
            let edges = index.store().edges_out(&node.id, &[]).unwrap();
            for edge in &edges {
                if *path == file && edge.kind == EdgeKind::Calls
                    && edge.metadata.as_ref().and_then(|m| m.get("synthesizedBy")).and_then(|v| v.as_str()) == Some("interface-impl")
                {
                    let target = index.store().node_by_id(&edge.target).unwrap().unwrap();
                    actual.push(format!("{} -> {}", label(&node, file), label(&target, file)));
                }
            }
            let links: Vec<_> = edges.iter().filter(|e| matches!(e.kind, EdgeKind::Contains | EdgeKind::Extends | EdgeKind::Implements))
                .map(|e| (e.kind, index.store().node_by_id(&e.target).unwrap().map(|n| (n.file_path, n.qualified_name))))
                .collect();
            graph.push((node.file_path, node.qualified_name, node.kind, node.is_static, links));
        }
    }
    actual.sort();
    assert_eq!(actual, expected, "stored graph: {graph:#?}");
}

fn static_index() -> SynthIndex {
    let index = SynthIndex::new(&[("src/classes.ts", CLASSES), ("src/classes.js", CLASSES), ("src/shapes.ts", SHAPES)], true);
    index.synthesize();
    index
}

// js-static-override-dispatch.test.ts:174-183, five exact qualified-name pairs.
const STATIC_EXPECTED: &[&str] = &[
    "IB::go -> Both::go", "IB::go -> ID::go", "Mixed::m -> InstanceOnly::m",
    "static Mixed::m -> static StaticOnly::m", "static SB::make -> static SD::make",
];

// jsx-override-dispatch.test.ts:25-32, 77-85: the same exact pairs for each language.
const WIDGET_EXPECTED: &[&str] = &["Widget::render -> Button::render", "static Widget::create -> static Button::create"];

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_typescript_static_and_instance_overrides", || {
        let index = static_index();
        assert_overrides(&index, "src/classes.ts", &["src/classes.ts"], STATIC_EXPECTED);
    }),
    ("rit_javascript_static_and_instance_overrides", || {
        let index = static_index();
        assert_overrides(&index, "src/classes.js", &["src/classes.js"], STATIC_EXPECTED);
    }),
    // js-static-override-dispatch.test.ts:161-164, 184: a static implementation does not match an instance requirement.
    ("rit_typescript_interface_implementation_excludes_static", || {
        let index = static_index();
        assert_overrides(&index, "src/shapes.ts", &["src/shapes.ts"], &["Shape::area -> Circle::area"]);
    }),
    ("rit_tsx_widget_overrides", || {
        let index = SynthIndex::new(&[("src/widgets.tsx", WIDGETS)], false);
        index.synthesize();
        assert_overrides(&index, "src/widgets.tsx", &["src/widgets.tsx"], WIDGET_EXPECTED);
    }),
    ("rit_jsx_widget_overrides", || {
        let index = SynthIndex::new(&[("src/widgets.jsx", WIDGETS)], false);
        index.synthesize();
        assert_overrides(&index, "src/widgets.jsx", &["src/widgets.jsx"], WIDGET_EXPECTED);
    }),
    // jsx-override-dispatch.test.ts:34-45, 87-91: both base declarations dispatch across files.
    ("rit_ts_interface_and_abstract_base_dispatch_to_tsx", || {
        let index = SynthIndex::new(&[
            ("src/shape.ts", "export interface Shape { area(): number }\nexport abstract class Figure { abstract draw(): string; describe(): string { return this.draw(); } }\n"),
            ("src/Circle.tsx", "import { Shape, Figure } from './shape';\nexport class Circle extends Figure implements Shape {\n  area(): number { return 3; }\n  draw(): string { return \"o\"; }\n  view() { return <div />; }\n}\n"),
        ], true);
        index.synthesize();
        assert_overrides(&index, "src/shape.ts", &["src/shape.ts", "src/Circle.tsx"], &[
            "Figure::draw -> Circle::draw (Circle.tsx)", "Shape::area -> Circle::area (Circle.tsx)",
        ]);
    }),
    // jsx-override-dispatch.test.ts:47-50, 94-95: the reverse cross-language direction.
    ("rit_tsx_base_dispatches_to_ts_subclass", || {
        let index = SynthIndex::new(&[
            ("src/BaseEmail.tsx", "export class BaseEmail { subject() { return \"\"; } render() { return <p />; } }\n"),
            ("src/WelcomeEmail.ts", "import { BaseEmail } from './BaseEmail';\nexport class WelcomeEmail extends BaseEmail { subject() { return \"Welcome\"; } }\n"),
        ], true);
        index.synthesize();
        assert_overrides(&index, "src/BaseEmail.tsx", &["src/BaseEmail.tsx", "src/WelcomeEmail.ts"], &["BaseEmail::subject -> WelcomeEmail::subject (WelcomeEmail.ts)"]);
    }),
    // callback-synthesizer.ts:1872-1878: line is the base method's start line; registeredAt is the override's file:line.
    // The base is on line 1 and the override on line 2, so the two are told apart.
    ("rit_javascript_interface_edge_tags_are_persisted", || {
        let index = SynthIndex::new(&[("src/tags.js", "class IB { go() {} }\nclass ID extends IB { go() {} }\n")], false);
        index.synthesize();
        let edges: Vec<_> = index.synthesized().into_iter().filter(|e| e.metadata.as_ref().and_then(|m| m.get("synthesizedBy")).and_then(|v| v.as_str()) == Some("interface-impl")).collect();
        assert_eq!(edges.len(), 1, "stored graph: {:?}", index.store().nodes_by_file("src/tags.js").unwrap().iter().map(|n| (&n.qualified_name, index.store().edges_out(&n.id, &[]).unwrap())).collect::<Vec<_>>());
        let edge = &edges[0];
        assert_eq!(edge.kind, EdgeKind::Calls);
        assert_eq!(edge.provenance, Some(Provenance::Heuristic));
        assert_eq!(edge.line, Some(1));
        assert_eq!(metadata_json(edge), r#"{"synthesizedBy":"interface-impl","via":"go","registeredAt":"src/tags.js:2"}"#);
        assert!(!edge.metadata.as_ref().unwrap().contains_key("resolvedBy"));
    }),
];
