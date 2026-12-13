//! `is_unnamed_test_double`: a test double's method that nothing at the call names.

use resolve_receiver_words::owner_name;
use resolve_receiver_words::receiver_link;
use crate::says_test_double::says_test_double;
use resolve_receiver_words::split_camel_case;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Whether `method` belongs to a test double (`MockedResponse`, `FakeStore`) that neither the receiver's words nor the
/// calling file name (fork `isUnnamedTestDouble`): `resp.json()` is not the one `json` of a `MockedResponse`.
pub(crate) fn is_unnamed_test_double(
    method: &Node,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    let Some(owner) = owner_name(method) else {
        return false;
    };
    if !says_test_double(&split_camel_case(owner).join(" ")) {
        return false;
    }
    if split_camel_case(receiver_link(receiver))
        .iter()
        .any(|w| says_test_double(w))
    {
        return false;
    }
    !ctx.read_file(&r.file_path)
        .unwrap_or_default()
        .contains(owner)
}
