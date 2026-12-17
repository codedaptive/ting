// codechi:test zut
//! CFML receiver declarations, before type normalization. Expected values from fork name-matcher.ts:22919-22945.

use super::cfml_receiver_matcher::cfml_receiver_matcher;

#[test]
fn zut_cfml_receiver_matcher() {
    let read = cfml_receiver_matcher("svc").unwrap();
    for (line, expected) in [
        ("var svc = new UserService();", vec!["UserService"]),
        ("<cfset svc = new path.to.UserService()>", vec!["path.to.UserService"]),
        (r#"svc = createObject("component", "core.dao.UserService");"#, vec!["core.dao.UserService"]),
        ("svc = CreateObject('core.dao.UserService')", vec!["core.dao.UserService"]),
        ("svc = CREATEOBJECT('core.dao.UserService')", vec![]),
        ("function go(required UserService svc) {", vec!["UserService"]),
        ("function go(UserService svc, string name)", vec!["UserService"]),
        ("function go(string svc)", vec![]),
        (r#"<cfargument name="svc" type="model.UserService">"#, vec!["model.UserService"]),
        (r#"<CFARGUMENT TYPE="model.UserService" NAME="SVC">"#, vec!["model.UserService"]),
        (r#"property name="svc" inject="UserService";"#, vec!["UserService"]),
        (r#"<cfproperty type="UserService" name="svc">"#, vec!["UserService"]),
        (r#"property name="svc" inject="svc@core";"#, vec![]),
        (r#"property name="svcs" inject="UserService";"#, vec![]),
        ("svcx = new UserService();", vec![]),
    ] {
        assert_eq!(read(line), expected, "{line}");
    }
}

#[test]
fn zut_cfml_receiver_matcher_escapes_the_receiver() {
    let read = cfml_receiver_matcher("a.b").unwrap();
    assert_eq!(read("aXb = new Wrong(); a.b = new Right();"), ["Right"]);
}
