use resolve_base_model::context::MemoryContext;
use resolve_language_fake::{call, LocalNames};
use resolve_local_types::*;
use shared_model::Language;

#[test]
fn nearest_local_preserves_the_spelling_and_line() {
    let mut ctx = MemoryContext::default();
    let mut r = call("x.run", Language::Typescript);
    r.line = 3;
    let rule = LocalNames(r.language);
    let memo = Default::default();
    assert_eq!(infer_local_receiver_type("x", &r, &ctx), None);
    assert_eq!(typed_receiver_call("x", "run", &r, &ctx, &memo, &rule), None);
    ctx.add_file("file", "let x: First;
let x = new pkg.Second();
x.run()");
    assert_eq!(infer_local_receiver_reading("x", &r, &ctx), Some(("Second".into(), 2, "pkg.Second".into())));
    assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), Some(("Second".into(), 2)));
    assert_eq!(infer_local_receiver_type("x", &r, &ctx).as_deref(), Some("Second"));
    assert_eq!(js_written_receiver_type("x", "Second", &r, &ctx).as_deref(), Some("pkg.Second"));
    assert_eq!(js_written_receiver_type("x", "First", &r, &ctx), None);
    assert_eq!(typed_receiver_call("x", "run", &r, &ctx, &memo, &rule), Some(None));
    r.line = 1;
    assert_eq!(infer_local_receiver_type("x", &r, &ctx).as_deref(), Some("First"));
}
