//! Fork rust-enum-variant-reference.test.ts (#2328): expression/pattern paths reference their enum, variant
//! constructions link the variant, and nonvariant/std paths must not invent enum dependencies. Method-path call
//! selection in its associated-function controls belongs to `rust_receivers_enum_assoc_fn.rs`; their
//! reference-negative assertions are here.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

const MODE: &str = "pub enum Mode { A, B, C(u8), D { x: u8 } }\npub fn takes(_m: Mode) {}\npub fn current() -> Mode { Mode::B }\n";

fn referencers(g: &Graph, file: &str, name: &str) -> Vec<String> {
    let n = g
        .nodes()
        .iter()
        .find(|n| n.file_path == file && n.name == name && n.kind == NodeKind::Enum)
        .unwrap();
    let mut out: Vec<_> = g
        .into_node(&n.id, &[EdgeKind::References])
        .into_iter()
        .map(|(_, n)| format!("{}:{}", n.file_path, n.name))
        .collect();
    out.sort();
    out.dedup();
    out
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_expressions_patterns_values_and_self_paths_reference_the_enum_they_name", || {
        let own = format!(
            "{MODE}impl Mode {{ pub fn flip(&self) {{ match self {{ Self::A => (), _ => () }} }} }}\n"
        );
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"repro\"\n"),
            ("src/lib.rs", "pub mod mode; pub mod user; pub mod ops;\n"),
            ("src/mode.rs", &own),
            ("src/user.rs", "use crate::mode::{self, Mode};\npub fn code() { let m = mode::Mode::A; match m { mode::Mode::B => (), _ => () } }\npub fn pick() { let _m = Mode::B; }\npub fn tuple() { match mode::current() { Mode::C(x) => (), _ => () } }\npub fn structure() { if let crate::mode::Mode::D { x } = mode::current() {} }\npub fn ctor_value(xs: Vec<u8>) { xs.into_iter().map(Mode::C).count(); }\n"),
            ("src/ops.rs", "use crate::mode::Mode;\nimpl Mode { pub fn is_b(&self) -> bool { if let Self::B = self { true } else { false } } }\n"),
        ]);
        assert_eq!(
            referencers(&g, "src/mode.rs", "Mode"),
            [
                "src/mode.rs:current",
                "src/mode.rs:flip",
                "src/mode.rs:takes",
                "src/ops.rs:is_b",
                "src/user.rs:code",
                "src/user.rs:ctor_value",
                "src/user.rs:pick",
                "src/user.rs:structure",
                "src/user.rs:tuple",
            ]
        );
        let id = &g.node_in("src/user.rs", "pick").id;
        let positions: Vec<_> = g
            .out_of(|n| &n.id == id, &[EdgeKind::References])
            .into_iter()
            .map(|(e, _)| (e.line, e.column))
            .collect();
        assert_eq!(positions, [(Some(3), Some(25))]);
    }),
    ("rit_variant_constructions_still_link_the_variant_and_bare_variant_values_do_not_reference_the_enum", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"repro\"\n"),
            ("src/lib.rs", "pub mod mode; pub mod build; pub mod glob; pub mod other;\n"),
            ("src/mode.rs", MODE),
            ("src/other.rs", "pub enum Mode { A, Z }\n"),
            ("src/build.rs", "use crate::mode::Mode;\npub fn build() { let _c = Mode::C(3); let _d = Mode::D { x: 2 }; }\n"),
            ("src/glob.rs", "use crate::mode::Mode::*;\npub fn bare() { let _ = A; }\n"),
        ]);
        let id = &g.node_in("src/build.rs", "build").id;
        let mut out: Vec<_> = g
            .out_of(|n| &n.id == id, &[])
            .into_iter()
            .map(|(e, n)| format!("{}:{}", e.kind.as_str(), n.qualified_name))
            .collect();
        out.sort();
        assert_eq!(
            out,
            ["calls:Mode::C", "instantiates:Mode::D", "references:Mode"]
        );
        assert_eq!(
            referencers(&g, "src/mode.rs", "Mode"),
            ["src/build.rs:build", "src/mode.rs:current", "src/mode.rs:takes"]
        );
        assert!(referencers(&g, "src/other.rs", "Mode").is_empty());
    }),
    ("rit_only_an_enum_declaring_the_variant_can_be_a_reference_target", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"repro\"\n"),
            ("src/lib.rs", "pub mod matching; pub mod other; pub mod user;\n"),
            ("src/matching.rs", "pub enum Match { None, Ignore }\n"),
            ("src/other.rs", "pub struct Match;\n"),
            ("src/user.rs", "use crate::matching::Match;\npub enum ColorChoice { Auto, Ansi }\npub fn first() { let _m = Match::None; }\npub fn color() { let _c = termcolor::ColorChoice::AlwaysAnsi; }\n"),
        ]);
        assert_eq!(
            referencers(&g, "src/matching.rs", "Match"),
            ["src/user.rs:first"]
        );
        assert!(referencers(&g, "src/user.rs", "ColorChoice").is_empty());
        let n = g.node_in("src/other.rs", "Match");
        assert!(g.into_node(&n.id, &[EdgeKind::References]).is_empty());
    }),
    ("rit_std_and_associated_items_are_not_project_enum_variant_references", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"repro\"\n"),
            ("src/lib.rs", "pub mod shapes; pub mod user; pub mod mode; pub mod limits; pub mod other; pub mod util;\n"),
            ("src/shapes.rs", "pub enum Ordering { Less, Greater }\npub enum Option { Some, None }\n"),
            ("src/mode.rs", "pub enum Mode { A, B }\nimpl Mode { pub const ALL: [u8; 2] = [0, 1]; pub fn new() -> Mode { Mode::A } }\n"),
            ("src/other.rs", "pub enum Mode { A, Z }\n"),
            ("src/limits.rs", "pub struct Limits;\nimpl Limits { pub const MAX: u8 = 3; pub fn new() -> Self { Limits } }\n"),
            ("src/util.rs", "pub fn take() {}\n"),
            ("src/user.rs", "use std::cmp::{self, Ordering};\nuse crate::mode; use crate::other; use crate::limits::Limits; use crate::util;\npub fn sorted() { let _ = Ordering::Less; let _ = cmp::Ordering::Greater; let _ = std::cmp::Ordering::Less; }\npub fn first(o: Option<u8>) { match o { Option::Some(x) => (), Option::None => () } }\npub fn bare(o: Option<u8>, r: Result<u8, ()>) { match (o, r) { (Some(x), Ok(_)) => (), _ => () } }\npub fn cap() -> u8 { Limits::MAX }\npub fn all() -> usize { mode::Mode::ALL.len() }\npub fn via_module() { util::take(); }\npub fn via_ctor() { mode::Mode::new(); }\npub fn via_other() { let _ = other::Mode::A; }\npub fn via_mode() { let _ = mode::Mode::A; }\n"),
        ]);
        assert!(referencers(&g, "src/shapes.rs", "Ordering").is_empty());
        assert!(referencers(&g, "src/shapes.rs", "Option").is_empty());
        assert_eq!(
            referencers(&g, "src/other.rs", "Mode"),
            ["src/user.rs:via_other"]
        );
        assert_eq!(
            referencers(&g, "src/mode.rs", "Mode"),
            ["src/mode.rs:new", "src/user.rs:via_mode"]
        );
        let id = &g.node_in("src/user.rs", "via_module").id;
        assert!(g
            .out_of(|n| &n.id == id, &[EdgeKind::References])
            .is_empty());
    }),
];
