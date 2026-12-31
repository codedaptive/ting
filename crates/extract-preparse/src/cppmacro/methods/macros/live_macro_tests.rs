// codechi:test zit
use super::{live_macro, CppMacro};

fn at(name: &str, at: usize) -> CppMacro {
    CppMacro { name: name.into(), params: Vec::new(), body: Vec::new(), at }
}

#[test]
fn takes_the_last_define_before_unless_undefined_since() {
    let (a, b, other) = (at("M", 10), at("M", 50), at("N", 60));
    let macros = [&a, &b, &other];
    let undefs = vec![("M".to_string(), 30)];
    assert_eq!(live_macro(&macros, &undefs, "M", 5), None);
    assert_eq!(live_macro(&macros, &undefs, "M", 20).map(|m| m.at), Some(10));
    assert_eq!(live_macro(&macros, &undefs, "M", 40), None);
    assert_eq!(live_macro(&macros, &undefs, "M", 70).map(|m| m.at), Some(50));
    assert_eq!(live_macro(&macros, &undefs, "N", 70).map(|m| m.at), Some(60));
}
