//! `rust_read_type`: strip references and record deref wrappers in order before Rust type lookup.

use resolve_base_cache::owned_captures;
use crate::rust_is_std_wrapper_path::rust_is_std_wrapper_path;
use crate::rust_path_head::rust_path_head;
use crate::rust_read_kind::rust_read_kind;
use crate::rust_type_read::RustTypeRead;
use crate::rust_written_type::RustWrittenType;
use resolve_rust_tokens::split_rust_top_level;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

pub fn rust_read_type(
    written: &RustWrittenType,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustTypeRead {
    let mut wrappers = written.wrappers.clone();
    let mut t = written.text.trim().to_string();
    let by_ref = t.starts_with('&');
    // Bound work on deeply nested type text to eight reference/wrapper peeling passes.
    for _ in 0..8 {
        let before = t.clone();
        if let Some(m) = owned_captures(r"^(?:&\s*(?:'\w+\s+)?(?:mut\s+)?|mut\s+)", &t) {
            t = t[m[0].len()..].trim().to_string();
        }
        // Qualified project types keep their identity; only bare or std/core/alloc roots use wrapper tables.
        if let Some((path, name, args)) = rust_path_head(&t) {
            if matches!(
                name.as_str(),
                "Box"
                    | "Rc"
                    | "Arc"
                    | "Pin"
                    | "Cow"
                    | "MutexGuard"
                    | "RwLockReadGuard"
                    | "RwLockWriteGuard"
                    | "Ref"
                    | "RefMut"
                    | "ManuallyDrop"
            ) && rust_is_std_wrapper_path(&path)
                && t.contains('<')
            {
                wrappers.push(name);
                t = split_rust_top_level(&args, b',')
                    .into_iter()
                    .filter(|a| !a.starts_with('\''))
                    .collect::<Vec<_>>()
                    .join(", ");
            }
        }
        if t == before {
            break;
        }
    }
    let mut read = RustTypeRead {
        kind: rust_read_kind(&t, written, r, cx),
        wrappers,
        by_ref,
        written: written.clone(),
    };
    if let Some(known) = written.bounds.get(&t) {
        read.written = known.clone();
    }
    read
}
