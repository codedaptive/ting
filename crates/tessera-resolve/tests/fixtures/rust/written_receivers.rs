const ISSUE: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"repro\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nserde_json = \"1\"\n",
    ),
    (
        "src/main.rs",
        r#"use std::collections::HashMap;
use serde_json::Value as J;

pub enum Val {
    Null,
    Int(i64),
    List(Vec<Val>),
}

pub struct Obj {
    keys: Vec<String>,
}

impl Obj {
    pub fn contains(&self, k: &str) -> bool {
        self.keys.iter().any(|x| x == k)
    }
}

pub struct Ext;

impl Ext {
    pub fn get(name: &str) -> Ext {
        let _ = name;
        Ext
    }
}

pub struct Fail;

impl From<std::io::Error> for Fail {
    fn from(_: std::io::Error) -> Fail {
        Fail
    }
}

pub struct Xyz {
    x: f64,
}

pub struct Stat {
    n: f64,
}

pub trait ToVal {
    fn to_val(&self) -> Val;
}

impl ToVal for Xyz {
    fn to_val(&self) -> Val {
        Val::Int(self.x as i64)
    }
}

impl ToVal for Stat {
    fn to_val(&self) -> Val {
        Val::Int(self.n as i64)
    }
}

// 1. slice::contains, not Obj::contains
fn slice_has(names: &[&str], k: &str) -> bool {
    names.contains(&k)
}

// 2. HashMap::get on a struct field, not Ext::get
pub struct Vis {
    map: HashMap<String, i32>,
}

fn map_get(vis: &Vis) -> Option<&i32> {
    vis.map.get("a")
}

// 3. serde_json::Value::from via alias J, not Fail::from
fn to_json(i: i64) -> J {
    J::from(i)
}

// 4. method on struct literal: Xyz::to_val, not Stat::to_val
fn centroid() -> Val {
    Xyz { x: 1.0 }.to_val()
}

fn main() {
    let o = Obj { keys: vec![] };
    let _ = o.contains("a");
    let _ = Ext::get("x");
    let _ = Stat { n: 0.0 }.to_val();
    let _ = slice_has(&["a"], "a");
    let _ = map_get(&Vis { map: HashMap::new() });
    let _ = to_json(1);
    let _ = centroid();
    let _ = Val::List(vec![Val::Null]);
}
"#,
    ),
];

const VARIANTS: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"variants\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nserde_json = \"1\"\n",
    ),
    ("src/main.rs", "mod chains;\nmod config;\nmod paths;\n\nfn main() {}\n"),
    (
        "src/config.rs",
        r#"pub struct Config {
    pub port: u16,
}

impl Config {
    pub fn load() -> Config {
        Config { port: 1 }
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}

/// A project type named like `serde_json::Value`.
pub struct Value;

impl Default for Value {
    fn default() -> Value {
        Value
    }
}

pub struct Fail;

impl From<std::io::Error> for Fail {
    fn from(_: std::io::Error) -> Fail {
        Fail
    }
}
"#,
    ),
    (
        "src/chains.rs",
        r#"use std::collections::HashMap;

use crate::config::Config;

pub struct Inner {
    pub map: HashMap<String, i32>,
    pub cfg: Config,
}

pub struct Outer {
    pub inner: Inner,
    pub pair: (Config, u8),
}

pub struct Wrap(pub Config);

/// Namesakes of the methods the calls below make, beside them.
pub struct Dial;

impl Dial {
    pub fn port(&self) -> u16 {
        0
    }

    pub fn get(&self, _k: &str) -> Option<&i32> {
        None
    }
}

pub enum Shape {
    Circle { r: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        0.0
    }
}

pub struct Room {
    pub w: f64,
}

impl Room {
    pub fn area(&self) -> f64 {
        self.w
    }

    pub fn fresh(&self) -> f64 {
        Self { w: 2.0 }.area()
    }
}

impl Outer {
    pub fn deep_std(&self) -> Option<&i32> {
        self.inner.map.get("a")
    }

    pub fn deep_project(&self) -> u16 {
        self.inner.cfg.port()
    }

    pub fn tuple_field(&self) -> u16 {
        self.pair.0.port()
    }
}

impl Wrap {
    pub fn tuple_self(&self) -> u16 {
        self.0.port()
    }
}

pub fn param_chain(o: &Outer) -> u16 {
    o.inner.cfg.port()
}

pub fn param_chain_std(o: &Outer) -> i32 {
    o.inner
        .map
        .get("b")
        .copied()
        .unwrap_or(0)
}

pub fn local_chain() -> u16 {
    let w = Wrap(Config::load());
    w.0.port()
}

pub fn literal() -> u16 {
    Config { port: 2 }.port()
}

pub fn literal_in_parens() -> u16 {
    (&Config { port: 3 }).port()
}

pub fn variant_literal() -> f64 {
    Shape::Circle { r: 1.0 }.area()
}

/// A trait a derive implements (axum-extra's `#[derive(TypedPath)]`): the impl is the macro's.
pub trait TypedPath {
    fn with_query_params(self, q: u8) -> u8
    where
        Self: Sized,
    {
        q
    }
}

#[derive(TypedPath, Debug)]
pub struct UsersShow {
    pub id: u32,
}

pub fn derived() -> u8 {
    UsersShow { id: 1 }.with_query_params(2)
}
"#,
    ),
    (
        "src/paths.rs",
        r#"use serde_json as json;
use serde_json::Value;

pub fn written_outside(i: i64) -> serde_json::Value {
    serde_json::Value::from(i)
}

pub fn crate_alias(i: i64) -> json::Value {
    json::Value::from(i)
}

pub fn unrenamed_outside() -> Value {
    Value::default()
}

pub fn written_default() -> serde_json::Value {
    serde_json::Value::default()
}
"#,
    ),
];

const KEEPS: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"keeps\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nserde_json = \"1\"\n",
    ),
    (
        "src/main.rs",
        r#"use std::io::Write as W;
use std::path::PathBuf;

use serde_json::Value;

pub struct Fail;

impl From<Fail> for PathBuf {
    fn from(_: Fail) -> PathBuf {
        PathBuf::new()
    }
}

pub trait Blank {
    fn blank() -> Self;
}

impl Blank for serde_json::Value {
    fn blank() -> Self {
        serde_json::Value::Null
    }
}

pub struct Sink;

impl std::io::Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn to_path(f: Fail) -> PathBuf {
    PathBuf::from(f)
}

fn blank() -> Value {
    Value::blank()
}

fn drain(s: &mut Sink) {
    let _ = W::flush(s);
}

fn main() {
    let _ = to_path(Fail);
    let _ = blank();
}
"#,
    ),
];
