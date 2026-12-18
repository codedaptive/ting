// codechi:test rit
use super::rust_lent_call;
use crate::rust::types::RustCallResult;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn option_lending_without_question_mark_is_authoritatively_stds() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("map", ReferenceKind::Edge(EdgeKind::Calls), 7, 4);
    let written = RustWrittenType {
        text: "Option<Thing>".into(),
        file: r.file_path.clone(),
        ..Default::default()
    };
    assert!(matches!(
        rust_lent_call(written, false, &r, cx),
        RustCallResult::Answer(None)
    ));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_project_types_own_lending_is_not_guessed() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("take", ReferenceKind::Edge(EdgeKind::Calls), 7, 4);
    let written = RustWrittenType {
        text: "Thing".into(),
        file: r.file_path.clone(),
        ..Default::default()
    };
    assert!(matches!(
        rust_lent_call(written, false, &r, cx),
        RustCallResult::NotApplicable
    ));
}
