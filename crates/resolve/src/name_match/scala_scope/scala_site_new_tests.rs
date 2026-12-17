// codechi:test rit
//! `ScalaSite::new` holds the reference and reads none of its facts.

use crate::name_match::ExactNameMemo;
use super::scala_site::ScalaSite;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

#[test]
fn a_new_site_holds_its_reference_and_has_read_nothing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", "import Utils._\nclass B {\n  bar()\n}\n");
    let r = uref("caller", "bar", EdgeKind::Calls.into(), "main.scala", Language::Scala, 3);
    let memo = ExactNameMemo::default();
    let site = ScalaSite::new(&r, &ctx, &memo);
    assert!(std::ptr::eq(site.r, &r));
    assert!(site.shape.get().is_none());
    assert!(site.binder.get().is_none());
    assert!(site.imports.get().is_none());
    assert!(site.imported_supertypes.get().is_none());
    assert!(site.enclosing_types.get().is_none());
}
