// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_safety_rewrite_preserves_every_flattened_star_branch() {
    // Oracle parse.js 309–343: +(*(a)|*(b)) becomes [ab]*, not just a*.
    let glob = CargoGlob::new("crates/+(*(a)|*(b))").unwrap();
    assert!(glob.is_match("crates/baba"));
    assert!(!glob.is_match("crates/c"));
}

#[test]
fn cargo_glob_safety_analysis_trims_simple_branches_like_javascript() {
    // Oracle: +(*( a )|*(b)) also rewrites to [ab]* (parse.js 122–139, 297).
    let glob = CargoGlob::new("crates/+(*( a )|*(b))").unwrap();
    assert!(glob.is_match("crates/abba"));
    assert!(!glob.is_match("crates/c"));
}
