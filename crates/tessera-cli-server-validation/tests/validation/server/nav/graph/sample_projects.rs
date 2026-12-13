use super::*;

/// The fork's truncation project (`cli-truncation.test.ts`), its no-colour file (`color.ts`, `cli-no-color.test.ts`)
/// and a fifteen-function call chain in one file (`f<i>` on line i+1 calls `f<i-1>`) for impact depths.
pub(super) fn small() -> Rc<Project> {
    let lib = [
        "export function target() {}",
        "export function helperA() {}",
        "export function helperB() {}",
        "export function helperC() {}",
        "export function source() { helperA(); helperB(); helperC(); }",
        "export function TargetHitOne() {}",
        "export function TargetHitTwo() {}",
        "export function TargetHitThree() {}",
    ]
    .join("\n");
    let mut files: Vec<(String, String)> = vec![("lib.ts".into(), lib)];
    for i in 0..3 {
        files.push((
            format!("caller-{i}.ts"),
            format!("import {{ target }} from './lib';\nexport function caller{i}() {{ target(); }}\n"),
        ));
    }
    files.push((
        "color.ts".into(),
        "export function alpha(): number { return beta(); }\nexport function beta(): number { return 1; }\n".into(),
    ));
    let chain: String = (0..15)
        .map(|i| if i == 0 { "function f0() {}\n".to_string() } else { format!("function f{i}() {{ f{}(); }}\n", i - 1) })
        .collect();
    files.push(("chain.ts".into(), chain));
    let refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    Project::indexed_once("cli-nav-graph-small", &refs)
}

pub(super) fn unlinked_callers() -> Rc<Project> {
    let lib = "pub enum Strategy {
    Literal(LiteralStrategy),
    Prefix(PrefixStrategy),
    Suffix(SuffixStrategy),
}

use self::Strategy::*;

pub struct LiteralStrategy;
impl LiteralStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.is_empty() }
}
pub struct PrefixStrategy;
impl PrefixStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.len() > 1 }
}
pub struct SuffixStrategy;
impl SuffixStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.len() > 2 }
}

pub fn matches(strategy: &Strategy, x: &str) -> bool {
    match *strategy {
        Literal(ref s) => s.is_match(x),
        Prefix(ref s) => s.is_match(x),
        Suffix(ref s) => s.is_match(x),
    }
}

pub fn lonely() {}
";
    Project::indexed_once("cli-nav-unlinked-callers", &[("src/lib.rs", lib)])
}

pub(super) fn call_sites() -> Rc<Project> {
    let mut source = String::from("export function target() {\n  target();\n}\nexport function multi() {\n  target();\n  target();\n  target();\n}\nexport function many() {\n");
    for _ in 0..12 {
        source.push_str("  target();\n");
    }
    source.push_str("}\n");
    Project::indexed_once("cli-nav-call-sites", &[("sites.ts", source.as_str())])
}
