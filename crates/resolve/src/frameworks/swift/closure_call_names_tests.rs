// codechi:test zut
use super::closure_call_names::closure_call_names;

#[test]
fn zut_regex_once_u1_calls_allow_whitespace_in_receiver_and_across_lines() {
    assert_eq!(closure_call_names("api ?.\n users !. fetch (x); other()"), ["api.users.fetch", "other"]);
}

#[test]
fn zut_receiver_spelling_deduplication_keywords_and_expression_chains_match_source_rules() {
    let body = "if (ok) { req?.auth!.require(User.self) }\nGreeter.audit(req).finish(req)\nGreeter.audit(req)\nlist[0].skip(req);\nplain(req)";
    assert_eq!(
        closure_call_names(body),
        ["req.auth.require", "Greeter.audit", "plain"]
    );
}

#[test]
fn zut_a_newline_after_a_call_does_not_admit_a_receiverless_name() {
    // The fork's expression-prefix guard permits whitespace, including a newline, after the preceding `)`.
    assert_eq!(
        closure_call_names("list[0].skip(req)\nplain(req)"),
        Vec::<String>::new()
    );
}

#[test]
fn zut_all_non_call_keywords_are_excluded() {
    assert!(closure_call_names("if(x) guard(x) switch(x) while(x) for(x) return(x) catch(x) case(x) in(x) try(x) await(x) throw(x) some(x) any(x)").is_empty());
}
