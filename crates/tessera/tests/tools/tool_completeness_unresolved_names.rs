// codechi:test zit
use serde_json::json;

use crate::indexed_repo::IndexedRepo;
use ::tool_nav::handlers::impact::handle_impact::handle_impact;

const SOURCE: &str = r#"
pub fn alpha() {}
pub fn beta() { alpha(); }
pub fn gamma() { beta(); }

pub enum Strategy { One(One), Two(Two), Three(Three) }
use self::Strategy::*;
pub struct One;
pub struct Two;
pub struct Three;
impl One { pub fn beta(&self) {} pub fn gamma(&self) {} }
impl Two { pub fn beta(&self) {} pub fn gamma(&self) {} }
impl Three { pub fn beta(&self) {} pub fn gamma(&self) {} }
pub fn unresolved(strategy: &Strategy) {
    match *strategy {
        One(ref s) => { s.beta(); s.gamma(); },
        Two(ref s) => s.gamma(),
        Three(_) => (),
    }
}
"#;

#[test]
fn zit_impact_unresolved_names_follow_failed_reference_counts() {
    let repo = IndexedRepo::new("unresolved-name-counts", &[("src/lib.rs", SOURCE)]);
    let result = handle_impact(
        &repo.project(),
        json!({"symbol": "alpha"}).as_object().unwrap(),
        None,
    );
    assert!(!result.is_error, "{}", result.content[0].text);
    let text = &result.content[0].text;
    let line = text.lines().find(|line| line.starts_with("May be missing edges:"));
    assert_eq!(
        line,
        Some("May be missing edges: 3 unresolved references named gamma, beta"),
        "{text}"
    );
}
