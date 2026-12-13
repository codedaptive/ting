//! `infer_go_local_receiver`: a Go receiver's type from its declaration in scope, with what that declaration says.

use resolve_receiver_patterns::GoReceiverDecl;
use crate::infer_local_receiver_reading::infer_local_receiver_reading;
use resolve_receiver_patterns::normalize_inferred_type_name;
use resolve_go_declarations::GoDecl;
use resolve_go_syntax::{go_named_type, go_value_is_call};
use resolve_go_types::go_written_type;
use resolve_go_values::{go_asserted_local_type, go_declared_value_type};
use resolve_go_qualifiers::go_ref_local_decl;
use resolve_go_memo::GoMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

/// The Go branch of the fork's `inferLocalReceiverType` given a `GoReceiverDecl` (name-matcher.ts:23522-23575), then
/// its pattern scan: the receiver's normalized type, with the filled `GoReceiverDecl`. In order:
/// - a local bound from a type assertion (`f, ok := w.(http.Flusher)`) whose type `go_written_type` can tell has the
///   asserted type (`asserted`, `raw`);
/// - a parameter or local whose declaration in scope writes its type (`c clock.PassiveClock`, `var mx *Mux`) has
///   that named type (`declared`, `raw`; `declared` is `Some(None)` and the answer `None` for a type literal);
/// - a local a call or a conversion gives its value (`r := chi.NewRouter()`, `m, err := newPair()`) has that value's
///   type, read in the file that writes it (`valued`, `raw`, `file`; `valued` is `Some(None)` and the answer `None`
///   for a value of no named type or of one from outside the project);
/// - else the declaration patterns (`infer_local_receiver_reading`), which set `raw` and `line`.
///
/// A declared or valued type answers after its qualifier: `PassiveClock` for `clock.PassiveClock`.
pub fn infer_go_local_receiver(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> (Option<String>, GoReceiverDecl) {
    let mut decl = GoReceiverDecl::default();
    let found = read(receiver, r, ctx, go, &mut decl);
    (found, decl)
}

fn read(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    decl: &mut GoReceiverDecl,
) -> Option<String> {
    if let Some(written) = go_asserted_local_type(receiver, r, ctx, go) {
        if let Some(asserted) = go_written_type(&written, r, ctx, go) {
            decl.asserted = Some(asserted);
            let found = normalize_inferred_type_name(&written).unwrap_or_else(|| written.clone());
            decl.raw = Some(written);
            return Some(found);
        }
    }
    let local = is_simple_name(receiver).then(|| go_ref_local_decl(receiver, r, ctx, go)).flatten();
    if let Some(written) = local.as_ref().and_then(|l| l.type_.as_deref()) {
        let named = go_named_type(written);
        decl.declared = Some(named.clone());
        let named = named?;
        decl.raw = Some(named.clone());
        return Some(unqualified(&named));
    }
    if let Some(valued) = local.as_ref().and_then(|l| valued_named(l, r, ctx, go, decl)) {
        return valued;
    }
    let (found, line, raw) = infer_local_receiver_reading(receiver, r, ctx)?;
    decl.raw = Some(raw);
    decl.line = Some(line);
    Some(found)
}

/// The answer for a local whose value is a call or a conversion (fork name-matcher.ts:23560-23574); `None` when its
/// value is no call or its type can't be read, which leaves the receiver to the patterns.
fn valued_named(
    local: &GoDecl,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    decl: &mut GoReceiverDecl,
) -> Option<Option<String>> {
    local.value?;
    let index = go.scopes.index(ctx, &r.file_path)?;
    if !go_value_is_call(local, &index.code) {
        return None;
    }
    let valued = go_declared_value_type(local, &r.file_path, &index, ctx, go, 0)?;
    let Some((valued, named)) = valued.and_then(|v| go_named_type(&v.text).map(|named| (v, named))) else {
        decl.valued = Some(None);
        return Some(None);
    };
    decl.file = Some(valued.file.clone());
    decl.valued = Some(Some(valued));
    decl.raw = Some(named.clone());
    Some(Some(unqualified(&named)))
}

/// The fork's `/^[A-Za-z_]\w*$/`, its `\w` ASCII.
fn is_simple_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// A named type after its package qualifier (`named.slice(named.indexOf('.') + 1)`).
fn unqualified(named: &str) -> String {
    named.split_once('.').map_or(named, |(_, name)| name).to_string()
}
