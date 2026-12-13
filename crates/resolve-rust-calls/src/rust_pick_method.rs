//! `rust_pick_method`: call-site file, type file, then path proximity; ties retain discovery order.

use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

pub fn rust_pick_method(
    methods: &[Node],
    files: &[String],
    r: &UnresolvedRef,
    confidence: f64,
    _cx: RustCx,
) -> Option<ResolvedRef> {
    let score = |m: &Node| {
        let shared = r
            .file_path
            .split('/')
            .zip(m.file_path.split('/'))
            .take_while(|(a, b)| a == b)
            .count();
        (
            m.file_path == r.file_path,
            files.contains(&m.file_path),
            shared,
        )
    };
    let mut best = methods.first()?;
    for m in methods.iter().skip(1) {
        if score(m) > score(best) {
            best = m;
        }
    }
    Some(ResolvedRef::new(
        r,
        &best.id,
        confidence,
        ResolvedBy::InstanceMethod,
    ))
}
