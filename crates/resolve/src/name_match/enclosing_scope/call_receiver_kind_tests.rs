// codechi:test rit
use super::call_receiver_kind::call_receiver_kind;
use super::receiver_kind::ReceiverKind;
use ::resolve_base::{context::MemoryContext, test_support::uref};
use ::shared::{EdgeKind, Language};

fn receiver(line: &str, language: Language) -> Option<ReceiverKind> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("site", line);
    let mut r = uref("caller", "run", EdgeKind::Calls.into(), "site", language, 1);
    r.column = u32::try_from(line.find("run").unwrap()).unwrap();
    call_receiver_kind(&r, &ctx)
}

// Fork name-matcher.ts:14211-14234 classifies the text before the selected name.
#[test]
fn zut_bare_call() {
    assert!(matches!(receiver("run()", Language::Java), Some(ReceiverKind::Bare)));
}

#[test]
fn zut_this_call() {
    assert!(matches!(receiver("this.run()", Language::Javascript), Some(ReceiverKind::This)));
}

#[test]
fn zut_super_call() {
    assert!(matches!(receiver("super.run()", Language::Java), Some(ReceiverKind::Super)));
}

#[test]
fn zut_optional_this_call() {
    assert!(matches!(receiver("this?.run()", Language::Typescript), Some(ReceiverKind::This)));
}

#[test]
fn zut_python_cls_call() {
    assert!(matches!(receiver("cls.run()", Language::Python), Some(ReceiverKind::This)));
}

#[test]
fn zut_javascript_unbound_self_is_browser_global() {
    assert!(receiver("self.run()", Language::Javascript).is_none());
}

#[test]
fn zut_other_receiver_chain_is_not_a_member_receiver() {
    assert!(receiver("a.b.run()", Language::Javascript).is_none());
}
