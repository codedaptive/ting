// codechi:test zut
use super::*;
#[test] fn followups_name_methods_without_turning_paths_or_local_functions_into_owners() {
    assert_eq!(follow_up_name("as_sql","method",Some("SQLCompiler::as_sql")),"SQLCompiler.as_sql");
    assert_eq!(follow_up_name("inner","function",Some("Outer::run::inner")),"inner");
    assert_eq!(follow_up_name("odd","method",Some("src/a.py::odd")),"odd");
}
#[test] fn only_methods_with_a_qualified_name_gain_an_owner() {
    assert_eq!(follow_up_name("run","method",None),"run");
    assert_eq!(follow_up_name("as_sql","function",Some("SQLCompiler::as_sql")),"as_sql");
    assert_eq!(follow_up_name("run","method",Some("run")),"run");
}
#[test] fn dollar_and_underscore_owners_are_identifiers() {
    assert_eq!(follow_up_name("render","method",Some("$app::render")),"$app.render");
    assert_eq!(follow_up_name("x","method",Some("_Internal::x")),"_Internal.x");
}
#[test] fn owners_starting_with_a_digit_or_holding_punctuation_are_not_identifiers() {
    assert_eq!(follow_up_name("x","method",Some("9Lives::x")),"x");
    assert_eq!(follow_up_name("x","method",Some("my-mod::x")),"x");
}
