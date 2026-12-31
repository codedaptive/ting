// codechi:test zit
//! Fork rust-self-field-types.test.ts (f2b04c92): a Rust call on a field of the impl's own type is a call on the type the
//! struct declares for the field: a generic parameter by the bounds the impl gives it, a trait object by its trait, a
//! pointer's own method its own (`Arc::clone`), a type name by the `use` that brings it into the file. A dependency's
//! type takes the project impl the path names, though the project declares a namesake. Fixture as in the fork's
//! `beforeAll`. The fork's `callsFrom` is `Graph::calls_at`.

use crate::support::e2e::Graph;
use ::shared::EdgeKind;

const CONFIG: &str = "pub struct Config;\n\nimpl Config {\n    pub fn load(&self) {}\n}\n";

const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nsemverlib = \"1\"\n",
    ),
    (
        "src/main.rs",
        "mod config_a;\nmod config_b;\nmod model;\nmod proc;\nmod range;\nmod use_range;\nmod ver;\nmod worker;\n\nfn main() {}\n",
    ),
    (
        "src/range.rs",
        "/// The project's own `Range`, a namesake of the dependency's.\npub struct Range;\n",
    ),
    (
        "src/ver.rs",
        r#"pub trait Lowest {
    fn lowest(&self) -> u32;
}

impl Lowest for semverlib::Range {
    fn lowest(&self) -> u32 {
        0
    }
}
"#,
    ),
    (
        "src/use_range.rs",
        r#"use semverlib::Range;

use crate::ver::Lowest;

pub fn check(r: Range) -> u32 {
    r.lowest()
}
"#,
    ),
    (
        "src/proc.rs",
        r#"pub trait Kill {
    fn kill(&mut self) -> bool;
}

/// The project's own `Child`, holding std's.
pub struct Child {
    child: std::process::Child,
}

impl Kill for Child {
    fn kill(&mut self) -> bool {
        self.child.kill().is_ok()
    }
}
"#,
    ),
    ("src/config_a.rs", CONFIG),
    ("src/config_b.rs", CONFIG),
    (
        "src/model.rs",
        r#"pub trait Store {
    fn save(&self);
}

pub trait Render {
    fn render(&self);
}

pub struct State;

impl Clone for State {
    fn clone(&self) -> Self {
        State
    }
}

pub struct Inner;

impl Inner {
    pub fn run(&self) {}
}

// Namesakes, which a guess by name alone may take.
pub struct Decoy;

impl Decoy {
    pub fn save(&self) {}
    pub fn run(&self) {}
}
"#,
    ),
    (
        "src/worker.rs",
        r#"use std::sync::Arc;

use crate::config_b::Config;
use crate::model::{Inner, Render, State, Store};

pub struct Worker<S: Store> {
    store: S,
    shared: Arc<State>,
    cfg: Config,
    view: Box<dyn Render>,
}

impl<S: Store> Worker<S> {
    pub fn tick(&self) {
        self.store.save();
        let _ = self.shared.clone();
        self.cfg.load();
        self.view.render();
    }
}
"#,
    ),
];

#[test]
fn rit_a_call_on_a_field_of_self_is_the_method_of_the_type_the_struct_declares_for_it() {
    // fork :154-160: `S: Store` -> `Store::save` (model.rs:2); `Arc<State>`'s `clone` is the Arc's, not State's;
    // `Config` is config_b's, the one the file uses (config_b.rs:4); `Box<dyn Render>` -> `Render::render` (model.rs:6).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/worker.rs", "tick"),
        ["src/config_b.rs@4", "src/model.rs@2", "src/model.rs@6"]
    );
}

#[test]
fn rit_a_project_type_sharing_a_std_types_name_is_no_self_loop_for_the_std_call() {
    // fork :162-168: `self.child.kill()` (line 12) is std's `Child::kill`; the impl's own `kill` (line 11) has no
    // outgoing call edge, so the std call is not a self-loop on the project's `Child`.
    let g = Graph::index(FILES);
    let calls = g.out_of(
        |n| n.file_path == "src/proc.rs" && n.name == "kill" && n.start_line == 11,
        &[EdgeKind::Calls],
    );
    assert_eq!(calls.len(), 0, "outgoing calls of the impl's kill");
}

#[test]
fn rit_a_call_on_a_dependencys_type_is_a_project_traits_impl_for_it_read_by_the_path_the_impl_writes() {
    // fork :171-175: `impl Lowest for semverlib::Range` (ver.rs:6), though the project has a `Range` of its own.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/use_range.rs", "check"), ["src/ver.rs@6"]);
}
