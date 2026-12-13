//! `is_csharp_built_in_receiver`: whether a C# receiver is a local of a built-in type.

use resolve_local_types::infer_local_receiver_type;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// Whether the local or parameter `receiver` is declared with a type starting with a lowercase ASCII letter
/// (`string s`, `int year`; `infer_local_receiver_type`), a C# built-in type, which only an extension method can
/// extend (fork name-matcher.ts:24833, `csharpBuiltInReceiver`). Only the local reading counts: a field of such a type
/// gives its call no target in the typed step already (`typed_receiver_call`, fork :24685).
pub fn is_csharp_built_in_receiver(receiver: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    infer_local_receiver_type(receiver, r, ctx).is_some_and(|t| t.starts_with(|c: char| c.is_ascii_lowercase()))
}
